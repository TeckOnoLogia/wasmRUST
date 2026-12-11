# wasmRUSTwasm SDK (B5)

Zero-dependency Node client for the build server and the CLI daemon, plus the
protocol schema. Works with Node >= 18 (global `fetch`).

## Build server

```js
import { BuildServerClient } from './sdk/wasmrustwasm_client.mjs';

const client = new BuildServerClient('http://127.0.0.1:8787', { token: '' });
const health = await client.health();
const caps = await client.capabilities();
const { zip } = await client.build(projectZip, { name: 'demo' });
const src = await client.buildSource('#[no_mangle] pub extern "C" fn run(n: i32) -> i32 { n * 2 }', { name: 'quick' });
const native = await client.buildNative(projectZip, { name: 'demo', main: 'run' });
const probe = await client.probe('[package]\\nname = "demo"\\nversion = "0.1.0"\\nedition = "2021"\\n');
```

Endpoints: `GET /health`, `GET /capabilities`, `POST /probe` (Cargo.toml body),
`POST /build`, `POST /build-source`, `POST /build-native`.
Optional `Authorization: Bearer <token>`; see `scripts/build_server.mjs`.

## Daemon

```js
import { DaemonClient } from './sdk/wasmrustwasm_client.mjs';

const daemon = new DaemonClient('target/debug/wasmrustwasm');
await daemon.start();
await daemon.ping();                 // -> "pong"
await daemon.check('/path/to/project');
await daemon.probe('/path/to/project');
await daemon.build('/path/to/project', '/tmp/out');
daemon.close();
```

The daemon speaks line-delimited JSON-RPC on stdin/stdout:
`{"id":1,"method":"ping","params":{}}` → `{"id":1,"ok":true,"result":"pong"}`.
Methods: `ping`, `check`, `probe`, `build`, `native` (native needs `out`, optional
`main`/`app`/`run`/`target`/`link`/`shared`).

## Schema

`sdk/protocol.schema.json` (JSON Schema 2020-12) documents health,
capabilities, probe and daemon request/response shapes. `scripts/sdk_test.mjs`
checks the schema definitions and runs the clients end-to-end against a local
build server and daemon; the result is written to `compat/b5-sdk.json`.
