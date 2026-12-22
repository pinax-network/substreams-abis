# Substreams ABIs

`substreams-abis` is a Rust crate plus companion Bun/TypeScript tooling for maintaining ABI files and generated Substreams Ethereum bindings.

For a maintainer-oriented map of edit points and workflows, see `docs/repo-navigation.md`.

## Repository layout

- `abi/`: source ABI JSON files (plus some fetched Solidity artifacts under token folders)
- `src/`: generated and curated Rust modules exposed by the crate
- `tests/`: Rust integration tests that decode real-world logs with generated bindings
- `lib/` + `cli.ts`: Bun/TypeScript CLI for ABI ingestion and maintenance tasks
- `tools/codegen/`: Rust ABI → binding generator used to write files into `src/`

Protocol folders may include explicit version scopes such as `v1/` and `v2/`
when contracts evolve across major deployments. Polymarket prediction-market
ABIs use this layout, with unchanged V1 contracts kept under
`abi/prediction/polymarket/v1`.

## Coverage areas

The repository currently includes modules and ABIs for:

- standards and extensions (`standard`)
- tokens and collections (`tokens`)
- DEXs and aggregators (`dex`), including [Velodrome Slipstream](abi/dex/velodrome/),
  [EulerSwap v1](abi/dex/eulerswap/) and the [ERC-4626 asset-to-asset hook](abi/dex/erc4626_hook/)
- bridges (`bridge`)
- lending (`lending`), including [Aave V3 and the Ethereum governance token](abi/lending/aave/)
  and [Compound V2 cTokens and V3 Comet](abi/lending/compound/)
- naming (`naming`)
- oracles (`oracle`)
- perps (`perps`)
- prediction markets (`prediction`)
- restaking (`restaking`)
- stablecoin systems (`stablecoin`)
- staking (`staking`)
- yield strategies (`yield`)

## Quickstart (Rust)

```rust
use substreams_abis::standard::erc20::events::Transfer;
use substreams_ethereum::Event;

for trx in block.transactions() {
  for (log, _call_view) in trx.logs_with_calls() {
    let Some(transfer) = Transfer::match_and_decode(log) else {
      continue;
    };

    // transfer.from
    // transfer.to
    // transfer.value
  }
}
```

Generated event decoders accept any `substreams_ethereum::LogLike`: an owned
`Log`, a `LogView`, or buffa's `LogLazyView`.

`match_and_decode` decodes a log only if `match_log` accepts it, and
`match_log` also compares the first topic with the event's signature. `decode`
checks the topic count and data length but not the signature, so call it only
after `match_log`: on its own it also accepts another event of the same shape,
such as an ERC-20 `Approval`, as a `Transfer`.

### Strict event decoding

Use `Transfer::match_and_decode_strict(&log)` to require exact topic and
data lengths, zero address padding and canonical integer widths, including
sign extension. This opt-in method returns `Option<Self>` on these events.

| Binding | Events |
| --- | --- |
| ERC-20 | `Transfer` |
| Uniswap V2 | `PairCreated`, `Swap` |
| Uniswap V3 | `Swap` |
| Uniswap V4 | `Initialize`, `Swap` |
| PancakeSwap V3 | `PoolCreated`, `Swap` |
| [Velodrome Classic](abi/dex/velodrome/) | `PoolCreated`, `Swap` |
| Velodrome Slipstream | `PoolCreated` |
| EulerSwap v1 | `Swap` |
| ERC-4626 asset-to-asset hook | `HookSwap` |
| [Algebra](abi/dex/algebra/) | `Pool`, `CustomPool`, nine-field `Swap` |
| [Balancer V1](abi/dex/balancer/) | `LogNewPool`, `LogSwap` |
| [Balancer V2](abi/dex/balancer/) | `PoolRegistered`, `TokensRegistered`, `Swap` |
| [Curve CryptoSwap NG](abi/dex/curvefi/) | `TwocryptoPoolDeployed`, `TricryptoPoolDeployed`, seven-field `TokenExchange` |
| [DODO V2](abi/dex/dodo/) | `NewDpp`, `NewDsp`, `NewDvm`, `DodoSwap` |
| [Fluid T1](abi/dex/fluid/) | `DexT1Deployed`, `Swap` |
| [IPropAMM](abi/dex/propamm/) | `Swapped` |
| [Maverick V2](abi/dex/maverick/) | `PoolCreated`, `PoolSwap` |
| [Metric OMM](abi/dex/metric/) | `PoolCreated`, `Swap` |

[The Ethereum tests](tests/ethereum_dex.rs) show how to decode a creation
event and a swap at the same pool. For the events above, strict readers also
check booleans, tuple members, array lengths and offsets, and UTF-8 strings
with zero padding.

These checks cover the encoding. Consumers still verify the emitter and
pool and determine direction. In particular, the [hook's signed amounts](abi/dex/erc4626_hook/)
depend on whether the caller specified the input or output.

## Compatibility

| `substreams-abis` | `substreams` | `substreams-ethereum` |
|-------------------|--------------|-----------------------|
| 2.x               | 0.8          | 0.12                  |
| 1.x               | 0.7          | 0.11                  |

The generated bindings expose `substreams` and `substreams-ethereum` types, so a
crate must use the versions listed for its `substreams-abis` major version.

## DEX integrations

Check [the shared DEX ABI workflow](.agents/skills/share-dex-abis/SKILL.md)
before adding a protocol to `substreams-evm-dex`. Its opt-in venue packages
use [strict event readers](#strict-event-decoding). Add and test missing
readers here first. The consumer pins the approved bindings and handles
venue attribution and swap normalization.

## Common maintenance workflow

1. Add or update ABI JSON files in the relevant `abi/...` directory.
2. Regenerate Rust bindings:

   ```bash
   cargo run --manifest-path tools/codegen/Cargo.toml
   ```

   You can also target only specific files or folders:

   ```bash
   cargo run --manifest-path tools/codegen/Cargo.toml -- abi/dex/uniswap/v4
   ```

3. Update `mod.rs` files where needed (for new modules).
4. Run verification:

   ```bash
   cargo test
   cargo check --target wasm32-unknown-unknown
   ```

   CI also regenerates every binding and fails if `src/` changes, so commit
   the codegen output together with the ABI change.

## CLI usage (Bun)

Requires Bun >= 1.4.3. Run `bun install` first: `bunfig.toml` turns off Bun's
auto-install of missing packages.

```bash
bun install
bun run cli.ts fetch-token SHIB 0x95aD61b0a150d79219dCF64E1E6Cc01f0B64C4cE --chain eth
bun run cli.ts fetch-all --chain base --missing --no-duplicates
bun run cli.ts filter-standard --delete
bun run cli.ts keccak -s "Transfer(address,address,uint256)"
bun run cli.ts build-registry -o token-registry.json
bun run cli.ts update-modules
```
