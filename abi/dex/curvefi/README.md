# Curve Finance

Stablecoin-focused AMM optimized for low-slippage swaps between pegged assets, also supporting volatile crypto pools.

## Contracts

| Contract | Address | Chain | Explorer |
|----------|---------|-------|----------|
| Tricrypto factory | `0x0c0e5f2ff0ff18a3be9b835635039256dc4b4963` | Ethereum | [Etherscan](https://etherscan.io/address/0x0c0e5f2ff0ff18a3be9b835635039256dc4b4963#code) |
| Tricrypto pool | `0x4ebdf703948ddcea3b11f675b4d1fba9d2414a14` | Ethereum | [Etherscan](https://etherscan.io/address/0x4ebdf703948ddcea3b11f675b4d1fba9d2414a14#code) |
| Twocrypto factory | `0x98ee851a00abee0d95d08cf4ca2bdce32aeaaf7f` | Ethereum | [Etherscan](https://etherscan.io/address/0x98ee851a00abee0d95d08cf4ca2bdce32aeaaf7f#code) |
| Twocrypto pool | `0x30059cf667721b6738938c7afdafe097511efeba` | Ethereum | [Etherscan](https://etherscan.io/address/0x30059cf667721b6738938c7afdafe097511efeba#code) |
| StableSwap (3pool) | `0xbEbc44782C7dB0a1A60Cb6fe97d0b483032FF1C7` | Ethereum | [Etherscan](https://etherscan.io/address/0xbEbc44782C7dB0a1A60Cb6fe97d0b483032FF1C7) |
| CryptoSwap (TriCrypto2) | `0xD51a44d3FaE010294C616388b506AcdA1bfAAE46` | Ethereum | [Etherscan](https://etherscan.io/address/0xD51a44d3FaE010294C616388b506AcdA1bfAAE46) |
| Factory | Various deployments | Ethereum | — |
| CryptoSwapFactory | Various deployments | Ethereum | — |

## CryptoSwap NG

[TricryptoPoolDeployed](TricryptoFactory.json) and
[TwocryptoPoolDeployed](TwocryptoFactory.json) carry fixed arrays of three
and two coins. Preserve that order to resolve the indices in the
[seven-field TokenExchange](CryptoSwapNG.json). The last two words carry
the fee and price scale. The shared reader uses the Tricrypto name
`packed_price_scale`. Twocrypto emits a single `price_scale` in the same
slot. The older [CryptoSwap](CryptoSwap.json) reader has five fields.

## Key Events

- **`TokenExchange`** — Emitted on every swap in a Curve pool
- **`AddLiquidity`** — Emitted when liquidity is added to a pool
- **`RemoveLiquidity`** — Emitted when liquidity is removed (balanced withdrawal)
- **`RemoveLiquidityOne`** — Emitted on single-sided liquidity removal
- **`PlainPoolDeployed`** — Emitted when a new plain pool is created via the Factory

## Overview

### StableSwap
Pool implementation for assets that trade near parity (e.g., USDC/USDT/DAI). Uses the StableSwap invariant for minimal slippage.

### CryptoSwap
Pool implementation for volatile asset pairs (e.g., ETH/BTC/USDT). Uses a modified invariant with internal price oracles.

### Factory
Permissionless factory for deploying new StableSwap pools and gauges.

### CryptoSwapFactory
Factory for deploying new CryptoSwap (volatile) pools.

## Links

- [Website](https://curve.fi)
- [Docs](https://resources.curve.fi)
- [GitHub](https://github.com/curvefi)
