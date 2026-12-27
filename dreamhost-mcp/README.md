# DreamHost MCP

This stdio server exposes the 50 operations in the pinned [DreamHost v1 OpenAPI document](https://developers.dreamhost.com/spec/external/json?version=v1). It covers DNS, websites, performance scans, traffic and logs, servers, server users, service instances, announcement lists, API identity and asynchronous tasks.

## Connect

[Generate a DreamHost API key](https://panel.dreamhost.com/?tree=api.dashboard) with the read and write permissions you need. See the [API key guide](https://help.dreamhost.com/hc/en-us/articles/17950447865480-creating-and-managing-api-keys) for the available permissions.

Add the raw key to `.env` in the server's working directory. For `cargo run` from the repository root, use the root `.env`.

```dotenv
DREAMHOST_API_KEY=your-key-here
```

Build from the repository root. The binary includes the generated tools and schema.

```sh
cargo build --release -p dreamhost-mcp
```

The server reads the key at startup and adds the `Bearer` prefix. An exported `DREAMHOST_API_KEY` takes precedence over the file. For clients that support an `mcpServers` map, set the working directory to the folder containing `.env` or pass the key through the client's environment.

```json
{
  "mcpServers": {
    "dreamhost": {
      "command": "/absolute/path/to/mcp_factory/target/release/dreamhost-mcp",
      "cwd": "/absolute/path/to/mcp_factory"
    }
  }
}
```

Call `getCurrentApiIdentity` with `{}` to check the account and key permissions. Call `listWebsites` with `{}` to see your sites. To filter DNS records, call `listDnsRecords` with `{"domain":"example.com","type":["A","AAAA"]}` using a domain you manage.

All 50 tools are enabled by default, including 21 writes such as server restarts, DNS changes, site conversions and announcement delivery. DreamHost enforces the key's permissions independently of these profiles. To restrict the catalog, set `MCP_FACTORY_PROFILES=read` or `MCP_FACTORY_PROFILES=write` in the server environment and restart the client.

For operations that accept `Idempotency-Key`, pass a UUID as that tool argument and reuse it only for retries of the same request. When a call returns a task ID, use `getTask` with a string such as `{"taskId":"928144"}` to check completion. Most tools take body fields directly. `createOrConvertHostedWebsite` takes its variant under `body`.

## Regenerate and test

The [API reference](https://developers.dreamhost.com/) loads the JSON snapshot saved in [openapi.json](openapi.json). Regeneration uses the repository's Python generator offline once its dependencies are installed. From the repository root, with Python 3.11+ and Rust including rustfmt, run

```sh
python3 -m venv generator/.venv
generator/.venv/bin/pip install -e generator
generator/.venv/bin/python dreamhost-mcp/generate.py
cargo build -p dreamhost-mcp
generator/.venv/bin/python dreamhost-mcp/test_server.py
```

The tests launch the debug binary over stdio and use a local mock API with a dummy key. To refresh the snapshot, download the public document, review the operation and schema changes, then repeat generation and testing.

```sh
curl -fsSL 'https://developers.dreamhost.com/spec/external/json?version=v1' -o dreamhost-mcp/openapi.json
```

Keep profile selection, mutation hints and conditional server-user input rules in [generate.py](generate.py). The generator owns `src/main.rs`, `src/tools.rs`, `src/resources.rs` and the manifest. The credential defaults live in [extensions.rs](src/extensions.rs) and [config.toml](config.toml).
