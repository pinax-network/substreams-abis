---
name: share-dex-abis
description: Check or add typed event bindings in substreams-abis before integrating a new EVM DEX, fork, deployment or ABI revision into substreams-evm-dex. Covers pool discovery, swap receipts and Fireparq parity.
---

# Share DEX event bindings

Start here for every DEX integration, including a new deployment of a supported family.
`substreams-abis` owns ABI decoding. A decoded event alone cannot identify a venue.

## Compare each event separately

1. Identify the chain, emitter and verified contract source at the sample block.
   For a proxy, check the active implementation and retain the proxy as the log emitter.
   Pair creation or initialization and successful swap receipts for the same
   pool. For a route without a pool, preserve the [execution log](../../../abi/dex/propamm/).
2. Compare the verified ABI with [abi/dex](../../../abi/dex/) and the public
   [Rust modules](../../../src/dex/mod.rs). Check event name, ordered types
   (including signedness, widths, tuples and arrays), `anonymous`, every `indexed`
   position and field meanings. Topic 0 omits indexing. Even the same topic count
   can hide a different arrangement of addresses in topics and data.
3. Reuse an exact typed match and record its import path. Check that it exposes
   the required reader. For example, Uniswap V3 and PancakeSwap V3
   share `PoolCreated`. [PancakeSwap's Swap](../../../abi/dex/pancakeswap/v3/Pool.json)
   appends two `uint128` protocol fees to the [Uniswap layout](../../../abi/dex/uniswap/v3/Pool.json).

## Prove the decoder here first

- For missing or changed layouts, follow [add-abi](../add-abi.md). Commit verified
  ABI JSON, source and deployment references, generated Rust and manual module
  exports together. Preserve incompatible historical layouts in separate modules.
  If the source or layout is uncertain, record the gap before adding a decoder.
- The opt-in DEX venue packages require `match_and_decode_strict`. If the
  type exists but lacks this method, [enable the strict reader](../../../docs/repo-navigation.md#strict-event-readers)
  for its ABI path and event name, then regenerate. Preserve the existing
  `Event` implementation. Reusing an existing strict reader needs no release.
- Replay original receipts as in [Unichain](../../../tests/dex_venues.rs)
  and [Ethereum](../../../tests/ethereum_dex.rs). Keep the chain, block,
  transaction hash, log index, emitter, topics and data together. Assert
  pool identity, asset order, raw amounts and fees where present.
  Use the [test helper](../../../tests/common/mod.rs)
  to compare strict and ordinary readers on valid logs and reject malformed
  copies. Include invalid sign extension or dynamic offsets where applicable.
  Bare `decode` skips the signature check.
- Run the [build, tests, WASM and regeneration checks](../build-and-test.md).
  If a new binding is needed, land it here before wiring the consumer.

## Hand off the verified types

In `substreams-evm-dex`, pin the reviewed commit in the
[venue package](https://github.com/pinax-network/substreams-evm-dex/blob/main/dex/venue-swaps/Cargo.toml).
Verify the resolved revision in `Cargo.lock` and commit it with the manifest.
Leave the legacy workspace pin unchanged. Import the generated types directly.
Do not use a floating branch, local ABI copies or hand-written decoders.
Leave chain and factory attribution, activation blocks, pool ownership, swap
direction and normalization to the consumer.

Use the same receipt fixtures to check Fireparq's native event tables against
the typed fields, then compare pool identity and both raw swap legs across
consumers. [Release only when instructed](../pr-workflow.md#releases).
