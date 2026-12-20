# Skill: Build and Test

## How It Works

Generated `.rs` files are **committed to git**. There is no `build.rs` — codegen is a separate step using `tools/codegen/`.

## Codegen

Run from the repository root. Replace the example path with the ABI file or
directory you changed.

```bash
cargo run --locked --manifest-path tools/codegen/Cargo.toml -- abi/dex/uniswap/v3/Pool.json
```

The generator writes bindings to `src/`. Check the generated paths and update
`mod.rs` exports manually. To reproduce the CI check after committing the
expected output, regenerate the entire tree and check for drift, including
untracked files.

```bash
cargo run --locked --manifest-path tools/codegen/Cargo.toml
git status --porcelain -- src
```

The status command should print nothing.

## Build

```bash
cargo build
```

Compiles the library from the already-generated `.rs` files. No codegen happens during build.

## Test

```bash
cargo test
```

Tests are in `tests/` — they verify that ABI decoding works for specific protocols.

## Wasm Check

```bash
cargo check --target wasm32-unknown-unknown
```

Substreams runs on WASM, so always ensure the crate compiles for `wasm32-unknown-unknown`.

## Common Build Failures

### Missing mod.rs entry
```
error[E0583]: file not found for module `newprotocol`
```
**Fix:** Add `pub mod newprotocol;` to the parent `mod.rs`.

### Module name mismatch
```
error[E0583]: file not found for module `my_contract`
```
**Fix:** The module name in `mod.rs` must match the generated `.rs` filename (lowercased file stem). Check what the codegen tool generated in `src/`.

### Rust keyword collision
```
error: expected identifier, found keyword `yield`
```
**Fix:** Use raw identifier: `pub mod r#yield;`

## Toolchain

- **Rust version:** 1.85 (specified in `rust-toolchain.toml`)
- **Target:** `wasm32-unknown-unknown` (for Substreams)
- **CI:** Build & Test (tests and wasm32 check) and Generated bindings (full regeneration)

## Before Pushing

Always run:
1. `cargo build` — verifies compilation
2. `cargo test` — verifies decoding works
3. `cargo check --target wasm32-unknown-unknown` — verifies WASM compatibility
