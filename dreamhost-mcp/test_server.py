"""Offline MCP protocol checks against a loopback DreamHost stand-in."""

import json
import os
import subprocess
import unittest
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, HTTPServer
from itertools import count
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Thread
from urllib.parse import parse_qs, urlsplit

ROOT = Path(__file__).resolve().parent
SPEC = json.loads((ROOT / "openapi.json").read_text())


def dns_example(method, status):
    operation = SPEC["paths"]["/v1/dns/{domain}"][method.lower()]
    return operation["responses"][str(status)]["content"]["application/json"]["example"]


class DreamHost(BaseHTTPRequestHandler):
    def respond(self):
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        self.server.calls.append((self.command, urlsplit(self.path), self.headers, body))
        status = 200 if self.command == "GET" else 202
        example = dns_example(self.command, status)
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(json.dumps(example).encode())

    do_GET = do_POST = respond


@contextmanager
def server(*, profiles=None, api_key=None):
    with TemporaryDirectory() as cwd, HTTPServer(("127.0.0.1", 0), DreamHost) as upstream:
        upstream.calls = []
        env = {k: v for k, v in os.environ.items() if not k.startswith("MCP_FACTORY_")}
        env.pop("DREAMHOST_API_KEY", None)
        (Path(cwd) / ".env").write_text("MCP_FACTORY_PROFILES=write\nDREAMHOST_API_KEY='file-key'\n")
        env["MCP_FACTORY_BASE_URL"] = f"http://127.0.0.1:{upstream.server_port}"
        if profiles:
            env["MCP_FACTORY_PROFILES"] = profiles
        if api_key:
            env["DREAMHOST_API_KEY"] = api_key
        binary = ROOT.parent / "target/debug/dreamhost-mcp"
        with subprocess.Popen(
            [binary], cwd=cwd, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
        ) as process:
            thread = Thread(target=upstream.serve_forever, daemon=True)
            thread.start()
            ids = count(1)

            def rpc(method, params):
                message = {"jsonrpc": "2.0", "method": method, "params": params}
                if not method.startswith("notifications/"):
                    message["id"] = next(ids)
                print(json.dumps(message), file=process.stdin, flush=True)
                if "id" in message:
                    return json.loads(process.stdout.readline())

            try:
                rpc("initialize", {
                    "protocolVersion": "2025-03-26",
                    "capabilities": {},
                    "clientInfo": {"name": "dreamhost-test", "version": "1"},
                })
                rpc("notifications/initialized", {})
                yield rpc, upstream.calls
            finally:
                process.stdin.close()
                upstream.shutdown()
                thread.join()
                process.wait(timeout=10)


class ServerTest(unittest.TestCase):
    def test_read_only_catalog_and_dns_filters(self):
        with server(profiles="read", api_key="test-key") as (rpc, calls):
            tools = rpc("tools/list", {})["result"]["tools"]
            expected = {path["get"]["operationId"] for path in SPEC["paths"].values() if "get" in path}
            self.assertEqual({tool["name"] for tool in tools}, expected)
            blocked = rpc("tools/call", {"name": "restartServer", "arguments": {"server": "test"}})
            self.assertTrue("error" in blocked or blocked["result"].get("isError"))
            self.assertFalse(calls)
            result = rpc("tools/call", {
                "name": "listDnsRecords",
                "arguments": {"domain": "example.com", "type": ["A", "AAAA"]},
            })
            self.assertFalse(result["result"].get("isError"), result)
            (method, url, headers, _), = calls
            self.assertEqual((method, url.path), ("GET", "/v1/dns/example.com"))
            self.assertEqual(parse_qs(url.query), {"type": ["A,AAAA"]})
            self.assertEqual(headers["Authorization"], "Bearer test-key")

    def test_default_catalog_and_write_bindings(self):
        with server() as (rpc, calls):
            tools = rpc("tools/list", {})["result"]["tools"]
            expected = {op["operationId"] for path in SPEC["paths"].values() for op in path.values()}
            self.assertEqual({tool["name"] for tool in tools}, expected)
            missing_shell = rpc("tools/call", {
                "name": "createServerUser",
                "arguments": {
                    "username": "testuser", "type": "shell", "server": "vps61862",
                    "password": "test-only-password",
                },
            })
            self.assertTrue("error" in missing_shell or missing_shell["result"].get("isError"))
            for args in (
                {"serverUserId": "123"},
                {"serverUserId": "123", "type": "sftp", "shell": "bash"},
            ):
                invalid = rpc("tools/call", {"name": "updateServerUser", "arguments": args})
                self.assertTrue("error" in invalid or invalid["result"].get("isError"))
            self.assertFalse(calls)
            key = "550e8400-e29b-41d4-a716-446655440000"
            records = [{"name": "api", "type": "A", "fields": {"ip": "192.0.2.10"}}]
            result = rpc("tools/call", {
                "name": "createDnsRecords",
                "arguments": {"domain": "example.com", "Idempotency-Key": key, "records": records},
            })
            self.assertFalse(result["result"].get("isError"), result)
            (method, url, headers, body), = calls
            self.assertEqual((method, url.path), ("POST", "/v1/dns/example.com"))
            self.assertEqual(headers["Idempotency-Key"], key)
            self.assertEqual(headers["Authorization"], "Bearer file-key")
            self.assertEqual(json.loads(body), {"records": records})
            self.assertEqual(result["result"]["structuredContent"], dns_example("POST", 202))


if __name__ == "__main__":
    unittest.main()
