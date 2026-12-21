# Velodrome

The central trading and liquidity marketplace on Optimism, using the ve(3,3) model to align liquidity incentives with governance.

## Contracts

| Contract | Address | Chain | Explorer |
|----------|---------|-------|----------|
| Router | `0xa062aE8A9c5e11aaA026fc2670B0D65cCc8B2858` | Optimism | [Optimistic Etherscan](https://optimistic.etherscan.io/address/0xa062aE8A9c5e11aaA026fc2670B0D65cCc8B2858) |
| PoolFactory | [0x31832f2a97fd20664d76cc421207669b55ce4bc0](https://github.com/velodrome-finance/indexer/blob/main/config.yaml) | Unichain (130) | [Uniscan](https://uniscan.xyz/address/0x31832f2a97fd20664d76cc421207669b55ce4bc0#code) |
| PoolFactory | Various deployments | Optimism | — |
| Slipstream CLFactory | `0x04625b046c69577efc40e6c0bb83cdbafab5a55f` | Unichain (130) | [Uniscan](https://uniscan.xyz/address/0x04625b046c69577efc40e6c0bb83cdbafab5a55f#code) |

## Key Events

- **`PoolCreated`** — Emitted when a new liquidity pool is deployed
- **`SetCustomFee`** — Emitted when a custom fee is configured for a pool
- **`SetFeeManager`** — Emitted when the fee manager is updated
- **`SetPauseState`** — Emitted when pool creation is paused or unpaused

## Overview

### Router
The swap router for executing trades across Velodrome pools. Supports both stable and volatile pool types.

### PoolFactory
Factory deploying new liquidity pools with configurable fees managed by veVELO governance.

### Slipstream CLFactory

The [event-only ABI](slipstream/CLFactory.json) contains the verified
factory's [PoolCreated event](https://github.com/velodrome-finance/slipstream/blob/main/contracts/core/interfaces/ICLFactory.sol).
Use `dex::velodrome::slipstream::clfactory::events::PoolCreated` for the
[two indexed tokens and indexed signed tick spacing](https://uniscan.xyz/tx/0x484f3df955f08e55ddde343c34ed6ba1b02e7d1e28053493f3baf4ab0e92b48e#eventlog).
The data contains the pool address. For the [pool's swap](https://uniscan.xyz/tx/0x19771c5ebdabcc51a07febf5bb140b542ba52d2d229afef86235bd8891d388ec#eventlog),
reuse `dex::uniswap::v3::pool::events::Swap`.

## Links

- [Website](https://velodrome.finance)
- [Docs](https://docs.velodrome.finance)
- [GitHub](https://github.com/velodrome-finance)
