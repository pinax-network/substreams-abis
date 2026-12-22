# Repo Navigation Guide

This document captures durable, tool-agnostic knowledge for navigating and editing `substreams-abis`.

## Workspace layout

- `Cargo.toml`: crate manifest for `substreams-abis`
- `src/`: Rust binding modules consumed by crate users
- `abi/`: source ABI JSON files (organized to mirror `src/` module categories)
- `tests/`: Rust integration tests for event decoding
- `tools/codegen/`: Rust code generator that converts ABI JSON files to Rust bindings
- `cli.ts`, `lib/`, `package.json`, `bun.lock`, `bunfig.toml`, `.npmrc`: Bun/TypeScript operational tooling for ABI management
- `.github/workflows/`: CI (`ci.yml`) and publish (`publish.yml`) entrypoints
- `target/`, `node_modules/`: build/dependency artifacts

## Architecture and data flow (mental model)

1. ABI JSON files are maintained under `abi/...`.
2. Code generation reads those ABI files and writes Rust modules into `src/...`.
   Event and function code comes from `substreams-ethereum-abigen`, using the `substreams-ethereum` version pinned in `tools/codegen/Cargo.toml`. Keep that version equal to the crate's own `substreams-ethereum` dependency, and regenerate every binding when it changes. Constructor modules are appended by `tools/codegen` itself and decode with `ethabi`, which is built without default features so it pulls no `getrandom` into wasm32 builds.
3. `mod.rs` files and `src/lib.rs` define the public module tree.
4. Integration tests under `tests/` validate decoding behavior against known logs.
5. CI runs `cargo test` and `cargo check --target wasm32-unknown-unknown`, and regenerates every binding with `tools/codegen` and fails if `src/` changes, so committed bindings cannot drift from their ABI files and the pinned generator.

The `abi/` and `src/` trees are intentionally parallel, so protocol/category placement in one generally indicates where the counterpart belongs in the other.
Some protocols also use explicit version scopes for major deployments. For example, Polymarket ABIs and bindings live under `prediction/polymarket/v1` and `prediction/polymarket/v2`; unchanged contracts stay in the older version scope instead of being duplicated into a newer one.

### Strict event readers

[Velodrome Slipstream](../abi/dex/velodrome/), [EulerSwap v1](../abi/dex/eulerswap/)
and the [ERC-4626 hook](../abi/dex/erc4626_hook/) use event-only ABI extracts.
For each [strict reader](../README.md#strict-event-decoding),
[the generator](../tools/codegen/src/strict.rs) selects the ABI path and
event name, then derives indexed positions and widths from the ABI itself.
[The private validator](../src/strict.rs) checks canonical words before
decoding. Keep existing `Event` methods unchanged. To add a strict reader,
add the event to the generator's list and regenerate its binding. It supports
single-word fields, static tuples and fixed arrays of those fields, dynamic
arrays of single-word elements, and strings. Dynamic offsets and lengths must
describe contiguous, non-overlapping tails in declaration order. Reject
unsupported shapes at generation time.

Run `cargo test --test dex_venues --test strict_regression --test ethereum_dex`
to check real receipts and malformed words. [Ethereum fixtures](../tests/fixtures/ethereum_dex.rs)
pair each swap with its factory or vault events. Keep the original block,
transaction, log index, emitter, topics and data together for each sample.

### Lending bindings

For [Aave](../abi/lending/aave/), use `lending/aave/governance` for Ethereum
`AaveTokenV3` and `lending/aave/v3` for the pool and its aTokens. The existing
`tokens/erc20/AAVE.json` describes a bridge token. For
[Compound](../abi/lending/compound/), `lending/compound/v2` covers the original
cUSDC and cETH contracts and `lending/compound/v3` covers Comet. Check the
deployment and event shapes in each protocol README before adding a revision.
Run `cargo test --test lending` for these bindings.

## Common task routing (where to edit for X)

- Integrate a DEX, fork or deployment:
  - Start with [share-dex-abis](../.agents/skills/share-dex-abis/SKILL.md).
  - Compare creation and swap events independently. Check the indexed positions
    before reusing an exported type. Keep receipt tests here and share the same
    cases with `substreams-evm-dex` and Fireparq.

- Add a new ABI for an existing protocol:
  - edit `abi/<category>/<protocol>/.../*.json`
  - run codegen
  - ensure the corresponding `src/.../mod.rs` exports are present

- Add a brand-new top-level category:
  - add directories in `abi/` and `src/`
  - add `pub mod <category>;` in `src/lib.rs`
  - add module declarations in relevant `mod.rs`

- Adjust token ingestion/cleanup tooling:
  - edit TypeScript CLI internals under `lib/*.ts`
  - command wiring lives in `cli.ts`

- Debug decode behavior:
  - start from a failing integration test in `tests/*.rs`
  - trace target contract bindings in `src/...`
  - verify ABI inputs in `abi/...`

- Update CI/publish behavior:
  - edit `.github/workflows/ci.yml`
  - edit `.github/workflows/publish.yml`

## Key command anchors

- Generate bindings for all ABIs:
  - `cargo run --manifest-path tools/codegen/Cargo.toml`

- Generate bindings for specific ABI paths:
  - `cargo run --manifest-path tools/codegen/Cargo.toml -- abi/dex/uniswap/v4`

- Validate crate behavior:
  - `cargo test`
  - `cargo check --target wasm32-unknown-unknown`

- Install the CLI's dependencies (Bun >= 1.4.3, from `bun.lock`; rules in `AGENTS.md`):
  - `bun install`

- Run CLI help and workflows:
  - `bun run cli.ts --help`
  - `bun run cli.ts fetch-token ...`
  - `bun run cli.ts fetch-all ...`
  - `bun run cli.ts filter-standard ...`
  - `bun run cli.ts keccak ...`
  - `bun run cli.ts build-registry ...`

## Generated/artifact directories vs source-of-truth

- Source-of-truth inputs:
  - `abi/**/*.json` (primary ABI definitions)
  - selected TypeScript operational code under `lib/`
  - manifests/workflows (`Cargo.toml`, `package.json`, `.github/workflows/*.yml`)

- Generated or environment artifacts:
  - `src/**/*.rs` binding files are code-generated from ABI files (with `mod.rs`/`lib.rs` maintained as module wiring and `src/strict.rs` maintained by hand)
  - `target/` build artifacts
  - `node_modules/` installed JS dependencies

- Mixed artifact area to treat carefully:
  - `abi/tokens/erc20/*.sol` are fetched source artifacts useful for inspection, but Rust generation consumes ABI JSON files.
