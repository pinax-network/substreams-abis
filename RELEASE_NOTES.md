# v2.3.0

## DEX event readers

Add 22 event layouts for Algebra, Metric, Curve CryptoSwap NG, Balancer V1 and V2, DODO V2, Fluid T1, Maverick V2 and IPropAMM. Velodrome classic pool creation and swap events now have strict readers alongside Slipstream.

The new opt-in readers validate indexed field layouts, integer widths, booleans, tuples, array bounds, dynamic offsets and string padding. Existing reader APIs remain available. Select the emitter, deployment block and execution type in the consumer. A decoded contract event alone cannot establish a pool identity.

# v2.2.0

## DEX event readers

Three new event bindings are available under `substreams_abis::dex`.

- `velodrome::slipstream::clfactory::events::PoolCreated` decodes two indexed tokens, signed indexed tick spacing and the new pool address.
- `eulerswap::v1::eulerswap::events::Swap` separates the indexed sender and recipient from the four net trade amounts and two reserves.
- `erc4626_hook::erc4626hook::events::HookSwap` exposes the pool ID, sender, signed token deltas and two LP fee amounts.

## Compatibility

The new bindings, ERC-20 `Transfer` and selected Uniswap and PancakeSwap events offer an opt-in `match_and_decode_strict` reader. It rejects malformed topic and data lengths, address padding, integer widths and sign extension. Existing readers retain their behavior. Consumers still verify the deployment and pool. For this ERC-4626 hook the input sign flips on exact-output trades, so establish direction from independent receipt evidence.

# v2.1.0

## Ethereum lending bindings

- Use `lending::aave::governance::aavetokenv3` for the AAVE governance token, including `delegateByType` and `DelegateChanged`. Match logs at the proxy address and verify the implementation at the block being decoded. The existing `tokens::erc20::aave` binding still targets the bridge token.
- Use `lending::compound::v2::cerc20` for the original cUSDC market and `lending::compound::v2::cether` for cETH. These bindings distinguish `mint(uint256)` from payable `mint()` and decode the three-field `AccrueInterest` event used by both deployments.

## Compatibility

The new modules are additive. Existing Aave V3 pool, aToken and Compound V3 Comet bindings are unchanged. The crate still uses `substreams` 0.8 and `substreams-ethereum` 0.12 and now declares Rust 1.83 as its minimum version. Applications remain responsible for storage layout and balance calculations.

Six new regression tests cover governance delegation, transfers, cToken minting, interest accrual, account snapshots and initial exchange rates. CI now regenerates all bindings and checks them against the committed source.

# v2.0.0

## Breaking Changes

- Upgraded to `substreams` 0.8.0 and `substreams-ethereum` 0.12.0, which replace prost with buffa for the Firehose block model. A crate using `substreams-abis` 2.x must use these versions too. `substreams-abis` 1.x stays on `substreams` 0.7 and `substreams-ethereum` 0.11.
- Regenerated every binding with `substreams-ethereum-abigen` 0.12.0. Event and function decoders now use the `substreams_ethereum::abi` readers and writers instead of `ethabi`. Struct names, fields, field types, topic hashes and method IDs are unchanged.
  - Event `match_log` and `decode` are generic over `substreams_ethereum::LogLike`, so they take an owned `Log`, a `LogView` or buffa's `LogLazyView`.
  - Event `decode` called without `match_log` is stricter. It returns an error when the log's topic count differs from the event's, where v1.x ignored extra topics and panicked on missing ones. It also returns an error when the data is shorter than the event's minimum encoded size, which `ethabi` sometimes accepted. `match_log` already required both, so `match_log`, `match_and_decode` and `decode` after a successful `match_log` behave as before.
  - Generated files no longer declare a file-level `INTERNAL_ERR` constant.
- `ethabi` 17.2 is now built without default features. Only the constructor decoders use it, and this keeps `getrandom` out of wasm32 builds now that `substreams-ethereum` no longer configures it.

## Changes

- Constructor decoders (`constructor::Constructor`) are now generated for every ABI that declares a constructor. Before, only bindings regenerated after constructor support was added (v1.5.0) had them.
- `tools/codegen` uses `substreams-ethereum` 0.12.0. Each constructor module declares its own `INTERNAL_ERR`.
- Removed an empty fourth topic from the ERC-20 `Transfer` test fixture (the on-chain log has three topics) and added a check that `decode` rejects the extra topic.

# v1.6.0

## New ABIs

### Prediction Markets

- Added Polymarket V2 contract ABIs and generated bindings:
  - `CTFExchange`
  - `NegRiskCTFExchange`
  - `CollateralToken`
  - `CollateralOnramp`
  - `CollateralOfframp`
  - `PermissionedRamp`
  - `CtfCollateralAdapter`
  - `NegRiskCtfCollateralAdapter`

## Documentation

- Scoped existing Polymarket contracts under `v1/` and added `v2/` for the new Polymarket V2 contracts.
- Documented V1-only Polymarket core trading, wallet factory, and resolution contracts that do not have V2 ABIs.

# v1.5.1

## Fixes

- Fixed the CurveFi `StableSwap` constructor deployment-input regression test so constructor arguments are sliced correctly from real creation input.
- Corrected the expected StableSwap constructor `fee` value in the deployment-input test to match the on-chain payload.

# v1.1.0

## ✨ New Protocols

### DEXes
- **CurveFi** — StableSwap (3pool), CryptoSwap (TriCrypto2), MetaPool Registry, CryptoSwap Factory
- **Bancor V3** — Network, NetworkInfo
- **Bancor Carbon** — Carbon Controller (on-chain order book DEX)
- **Balancer V2** — Vault (the main swap entry point)
- **Hashflow** — RFQ-based Router
- **ParaSwap** — Augustus Swapper V6.2
- **WOOFi** — WooRouterV2 (Arbitrum)
- **KyberSwap V2** — MetaAggregationRouterV2
- **Fraxswap** — TWAMM Router
- **ShibaSwap** — UniswapV2Router02

### Other
- **Maker/Sky** — Vat, DaiJoin, DSRManager (stablecoin)
- **Chainlink** — OffchainAggregator, FeedRegistry (oracle)
- **WETH9** — Wrapped ETH with deposit/withdrawal events (token)
- **Camelot** — Router, Factory (Arbitrum DEX)
- **Convex** — Booster, BaseRewardPool (yield)
- **LayerZero** — Endpoint, UltraLightNodeV2 (bridge)

## 📚 Documentation

- **Protocol READMEs** — Every protocol directory now has a README.md with contract addresses, chain deployments, key events, and documentation links
- **Token READMEs** — All 75+ ERC-20 tokens documented with multi-chain deployment addresses (via CoinGecko), plus USDC/USDT variant docs and 7 NFT collections
- **Agent Skills** — New `.agents/skills/` directory with structured instructions for AI agents: add-abi workflow, naming conventions, build/test guide, PR process

## 🔧 CI/CD

- Auto-publish to crates.io on new GitHub releases
- Removed `cargo fmt` CI check (generated code isn't formatted)

## 📊 Stats

- **13 categories**, **50+ protocols**, **120+ contract ABIs**
- **80+ ERC-20 token ABIs** with multi-chain addresses
- **7 ERC-721 collection ABIs**
