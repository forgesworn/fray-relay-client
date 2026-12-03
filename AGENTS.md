# fray-relay-client

Small Rust Nostr relay client: verified reads from a set of relays within a time limit, standing subscriptions across reconnects, publish with per-relay acknowledgements, NIP-42 authentication, and an in-memory fake (`FakeNetwork`) for tests. It starts its own two-thread tokio runtime on first use. Needs: Rust, as a git dependency. Internet access to Nostr relays you choose; a Nostr signer only for NIP-42 authentication and signed publishing. No money, no account. Relay order and health come from a git dependency pinned to a fixed revision in `Cargo.toml`; the crate uses edition 2024 (let-chains). The library is a pipe, not a gate: relay events are untrusted data.

## Build & Test

| Command | Purpose |
|---------|---------|
| `cargo test` | Run the tests (in-memory fake and local websocket servers on 127.0.0.1; no internet) |
| `cargo test --test ws -- --ignored` | Public-relay TLS test, ignored by default; only run on request |

No CI workflow exists. The README documents no separate build, lint or typecheck command.

## Structure

```
src/     lib.rs (client, connectors, fake relay), task.rs (Task<T>)
tests/   relays.rs, ws.rs, no_game_names.rs
```

## Conventions

- British English in prose and comments.
- Do not block inside the runtime. Its two threads also carry every relay connection. `publish`, `publish_acked`, `subscribe` and `Subscription::try_recv` return at once.
- Every relay event is checked against the subscription filters and for a valid id and signature before it is queued.
- Text supplied by a relay (CLOSED reasons, auth refusals) has control, bidi and zero-width characters removed before logging or surfacing.
- Log lines use the target `fray_relay_client`.
- Keep the fake relay as ordinary public code so dependants can test without a network.

## Key Files

| File | Purpose |
|------|---------|
| `src/lib.rs` | `Relay` and `Connector` traits, `WsConnector`, `AuthConnector`, `PoolConnector`, fetch and publish functions, `FakeNetwork` |
| `src/task.rs` | `Task<T>` with `poll()` and `wait(timeout)` |
| `tests/ws.rs` | Websocket behaviour, limits and flooding tests |
| `tests/no_game_names.rs` | Fails if a game name appears in library code |
| `NOTICE` | Provenance of the code |

## Common Pitfalls

- Do not name any game or application in library code; `tests/no_game_names.rs` fails the suite.
- Do not loosen the limits: 512 KiB message cap, 1024-message subscription queue with 256 slots per relay (last slot reserved for EOSE), 6 s dial timeout, 32 queued writes per relay for up to 120 s, at most 3 NIP-42 answers per connection.
- Kind 24133 events go to every listed relay and never to fallback relays.
- Do not change the pinned relay-health revision casually. Crates sharing a process share relay health only when they resolve the same revision; differing revisions build two runtimes and two incompatible `Task` types.
- `nostr` is pinned with `=`; keep it exact.
