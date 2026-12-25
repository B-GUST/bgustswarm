# `bgustswarm`

[![Crates.io](https://img.shields.io/crates/v/bgustswarm.svg)](https://crates.io/crates/bgustswarm) [![Docs.rs](https://docs.rs/bgustswarm/badge.svg)](https://docs.rs/bgustswarm) [![License](https://img.shields.io/badge/license-AGPL--3.0%20%7C%20Commercial-orange.svg)](./LICENSE) [![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org) [![GitHub](https://img.shields.io/badge/github-B--GUST%2Fbgustswarm-181717.svg)](https://github.com/B-GUST/bgustswarm) [![Showcase](https://img.shields.io/badge/showcase-bgustops.com-f97316.svg)](https://bgustops.com/portfolio/bgustflow-swarm) [![Docs](https://img.shields.io/badge/docs-mdBook-blue.svg)](https://bgustops.com/docs)

**Metacognitive Multi-Agent Swarm Microservice & Model Context Protocol (MCP) Server built in Rust (`Axum`).**

---

## Features

- **Multi-Agent Coordination** — Specialized agent personas with structured task decomposition, reflection loops, and prompt compilation (`prompt_compiler.rs`).
- **Model Context Protocol (MCP) Server** — Exposes B-GUST tools and workflows to MCP-compatible AI clients over HTTP/JSON-RPC.
- **Prefix-Friendly Inference Routing** — Designed to pair with `bgustinfer`'s RadixAttention KV-cache prefix sharing.

## Installation & Quickstart

```bash
cargo install bgustswarm
bgustswarm
```

## Configuration (Environment Variables)

| Variable | Default | Description |
|---|---|---|
| `BGUST_SWARM_PORT` | `8086` | HTTP & MCP server port |
| `BGUST_INFER_URL` | `http://127.0.0.1:8080` | Upstream `bgustinfer` OpenAI-compatible URL |
| `RUST_LOG` | `info,bgustswarm=debug` | Structured log filter |

## Attributions & Credits

- **Model Context Protocol (MCP)** — Open protocol specification for LLM tool integration
- [`SGLang`](https://github.com/sgl-project/sglang) (Apache-2.0) — Inspiration for shared-prefix multi-agent inference patterns
- [`axum`](https://github.com/tokio-rs/axum), [`tokio`](https://github.com/tokio-rs/tokio), [`utoipa`](https://github.com/juhaku/utoipa), [`bgust-common`](https://github.com/B-GUST/bgust-common)

---

## Contributing

Contributions from the open-source community are warmly welcome!

1. Fork this repository and create a branch (`git checkout -b feat/your-improvement`).
2. Run formatting, linting, and tests before opening a PR:
   ```bash
   cargo fmt --check
   CARGO_BUILD_JOBS=2 cargo clippy -j 2 --all-targets
   CARGO_BUILD_JOBS=2 cargo test -j 2
   ```
3. Follow the guidelines in [`CONTRIBUTING.md`](./CONTRIBUTING.md) and never commit `.env` files, credentials, or binary model weights.
4. Open a Pull Request describing **why** the change matters, **what** changed, and **how** it was tested.

---

## License

Dual-licensed under **AGPL-3.0-only** ([`LICENSE`](./LICENSE)) and the optional **B-GUST Commercial License** ([`COMMERCIAL_LICENSE.md`](./COMMERCIAL_LICENSE.md)).
