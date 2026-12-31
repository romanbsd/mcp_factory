"""End-to-end check of a generated Library API gRPC server over MCP stdio.

Usage: grpc_library.py <grpc-library-mcp binary>

The upstream is an in-memory LibraryService on Python grpcio, so the Rust client
is tested against an independent gRPC and protobuf implementation.
"""

import json
import os
import subprocess
import sys
import tempfile
import threading
from concurrent import futures
from pathlib import Path

# This process forks the binary under test; grpc's fork handlers only add noise.
os.environ.setdefault("GRPC_ENABLE_FORK_SUPPORT", "0")

import grpc
from google.protobuf import descriptor_pb2, descriptor_pool, message_factory

ROOT = Path(__file__).resolve().parents[2]
SERVICE = "google.example.library.v1.LibraryService"
TOKEN = "e2e-token"


class Library:
    """The RPCs the scenario uses; anything else answers UNIMPLEMENTED."""

    def __init__(self):
        files = descriptor_pb2.FileDescriptorSet.FromString(
            (ROOT / "examples/grpc-library/descriptors.pb").read_bytes()
        )
        pool = descriptor_pool.DescriptorPool()
        for file in files.file:
            pool.AddSerializedFile(file.SerializeToString())
        self.methods = pool.FindServiceByName(SERVICE).methods_by_name
        self.shelves = []
        self.books = {}

    def handler(self):
        handlers = {}
        for name, method in self.methods.items():
            if not hasattr(self, name):
                continue
            request = message_factory.GetMessageClass(method.input_type)
            response = message_factory.GetMessageClass(method.output_type)
            handlers[name] = grpc.unary_unary_rpc_method_handler(
                self.authorized(getattr(self, name), response),
                request_deserializer=request.FromString,
                response_serializer=response.SerializeToString,
            )
        return grpc.method_handlers_generic_handler(SERVICE, handlers)

    @staticmethod
    def authorized(function, response):
        def call(request, context):
            metadata = dict(context.invocation_metadata())
            if metadata.get("authorization") != f"Bearer {TOKEN}":
                context.abort(grpc.StatusCode.UNAUTHENTICATED, "bad token")
            return function(request, context, response)

        return call

    def find(self, name, context):
        if name not in self.books:
            context.abort(grpc.StatusCode.NOT_FOUND, f"{name} does not exist")
        return self.books[name]

    def CreateShelf(self, request, context, response):
        shelf = response(
            name=f"shelves/{len(self.shelves) + 1}", theme=request.shelf.theme
        )
        self.shelves.append(shelf)
        return shelf

    def ListShelves(self, request, context, response):
        start = int(request.page_token or 0)
        end = start + (request.page_size or 50)
        page = response(next_page_token=str(end) if end < len(self.shelves) else "")
        for shelf in self.shelves[start:end]:
            page.shelves.add().CopyFrom(shelf)
        return page

    def CreateBook(self, request, context, response):
        book = response()
        book.CopyFrom(request.book)
        book.name = f"{request.parent}/books/{len(self.books) + 1}"
        self.books[book.name] = book
        return book

    def GetBook(self, request, context, response):
        return self.find(request.name, context)

    def UpdateBook(self, request, context, response):
        book = self.find(request.book.name, context)
        for path in request.update_mask.paths:
            setattr(book, path, getattr(request.book, path))
        return book

    def DeleteBook(self, request, context, response):
        self.find(request.name, context)
        del self.books[request.name]
        return response()


class Mcp:
    """Minimal newline-delimited JSON-RPC client for one stdio server."""

    def __init__(self, binary, url, cwd, token=TOKEN):
        env = {k: v for k, v in os.environ.items() if not k.startswith("MCP_")}
        env |= {"MCP_FACTORY_BASE_URL": url, "MCP_FACTORY_BEARER_TOKEN": token}
        self.process = subprocess.Popen(
            [binary],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            env=env,
            cwd=cwd,
            text=True,
        )
        # A hung server fails the read below instead of hanging CI.
        self.watchdog = threading.Timer(30, self.process.kill)
        self.watchdog.start()
        self.id = 0

    def __enter__(self):
        client = {"name": "e2e", "version": "1.0"}
        self.request(
            "initialize",
            {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": client},
        )
        self.send({"method": "notifications/initialized"})
        return self

    def __exit__(self, *_):
        self.watchdog.cancel()
        self.process.kill()
        self.process.wait()

    def send(self, message):
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
        self.process.stdin.flush()

    def request(self, method, params):
        self.id += 1
        self.send({"id": self.id, "method": method, "params": params})
        for line in self.process.stdout:
            message = json.loads(line)
            if message.get("id") == self.id:
                return message
        raise AssertionError(f"server exited or timed out during {method}")

    def call(self, tool, **arguments):
        reply = self.request("tools/call", {"name": tool, "arguments": arguments})
        assert "result" in reply, reply
        assert not reply["result"].get("isError"), reply
        return reply["result"]["structuredContent"]

    def call_error(self, tool, **arguments):
        reply = self.request("tools/call", {"name": tool, "arguments": arguments})
        assert "error" in reply or reply["result"].get("isError"), reply
        return json.dumps(reply)


def scenario(mcp):
    tools = {t["name"]: t for t in mcp.request("tools/list", {})["result"]["tools"]}
    assert len(tools) == 11, sorted(tools)
    update = tools["UpdateBook"]["inputSchema"]["properties"]
    assert update["updateMask"]["type"] == "string", update
    assert tools["DeleteBook"]["annotations"]["destructiveHint"] is True
    assert tools["GetBook"]["annotations"]["readOnlyHint"] is True
    assert tools["GetBook"]["description"].startswith("Gets a book.")

    for theme in ("Fiction", "History", "Science"):
        mcp.call("CreateShelf", shelf={"theme": theme})
    first = mcp.call("ListShelves", pageSize=2)
    assert [s["theme"] for s in first["shelves"]] == ["Fiction", "History"], first
    rest = mcp.call("ListShelves", pageSize=2, pageToken=first["nextPageToken"])
    assert rest == {"shelves": [{"name": "shelves/3", "theme": "Science"}]}, rest

    book = mcp.call(
        "CreateBook",
        parent="shelves/1",
        book={"title": "Les Misérables", "author": "Hugo"},
    )
    assert book["name"] == "shelves/1/books/1", book

    # Only masked fields may change, so the new title must be ignored.
    changes = {"name": book["name"], "title": "X", "author": "V. Hugo", "read": True}
    mcp.call("UpdateBook", book=changes, updateMask="author,read")
    updated = mcp.call("GetBook", name=book["name"])
    assert updated == {**book, "author": "V. Hugo", "read": True}, updated

    assert mcp.call("DeleteBook", name=book["name"]) == {}
    assert "does not exist" in mcp.call_error("GetBook", name=book["name"])
    # Rejected by the generated schema, before reaching the upstream.
    error = mcp.call_error("ListShelves", pageSize="two")
    assert "is not of type" in error, error


def main():
    binary = str(Path(sys.argv[1]).resolve())
    server = grpc.server(futures.ThreadPoolExecutor(max_workers=4))
    server.add_generic_rpc_handlers((Library().handler(),))
    port = server.add_insecure_port("127.0.0.1:0")
    server.start()
    url = f"http://127.0.0.1:{port}"
    try:
        # An empty working directory keeps local config files out of the test.
        with tempfile.TemporaryDirectory() as cwd:
            with Mcp(binary, url, cwd) as mcp:
                scenario(mcp)
            with Mcp(binary, url, cwd, token="wrong") as mcp:
                assert "bad token" in mcp.call_error("ListShelves")
    finally:
        server.stop(None)
    print("grpc library e2e: ok")


if __name__ == "__main__":
    main()
