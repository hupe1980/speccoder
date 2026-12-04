# speccoder-web

`speccoder ui` serves the embedded Svelte app and its API on the loopback interface. A per-start token protects the host.

Test Review lets the owner choose an expected outcome. Code compares revisions and replays reviewed examples. Feedback connects producer and consumer projects through conversations and dependency checks.

Entry points:

- `serve` — the host on a port: the embedded interface, the API and the live event stream.
- `router` — the same as an axum router over `Shared` state.

This internal crate follows speccoder’s version. Its API can change in a minor release.

[API docs](https://docs.rs/speccoder-web) · [Guide](https://hupe1980.github.io/speccoder/docs/web/) · [Repository](https://github.com/hupe1980/speccoder)

Licensed under either of Apache-2.0 or MIT, at your option.
