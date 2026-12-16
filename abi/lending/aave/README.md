# Aave

The largest decentralized lending and borrowing protocol, enabling users to supply and borrow crypto assets with variable interest rates.

## Contracts

| Contract | Address | Chain | Explorer |
|----------|---------|-------|----------|
| AAVE governance token (proxy) | `0x7fc66500c84a76ad7e9c93437bfc5ac33e2ddae9` | Ethereum | [Blockscout](https://eth.blockscout.com/api/v2/smart-contracts/0x7fc66500c84a76ad7e9c93437bfc5ac33e2ddae9) |
| AaveTokenV3 (implementation) | `0x5d4aa78b08bc7c530e21bf7447988b1be7991322` | Ethereum | [Blockscout](https://eth.blockscout.com/api/v2/smart-contracts/0x5d4aa78b08bc7c530e21bf7447988b1be7991322) |
| V3 Pool | `0x87870Bca3F3fD6335C3F4ce8392D69350B4fA4E2` | Ethereum | [Etherscan](https://etherscan.io/address/0x87870Bca3F3fD6335C3F4ce8392D69350B4fA4E2) |
| AToken | Various deployments | Ethereum | — |
| VariableDebtToken | Various deployments | Ethereum | — |
| AaveOracle | Various deployments | Ethereum | — |
| PoolAddressesProvider | Various deployments | Ethereum | — |

## Key Events

- **`Supply`** — Emitted when a user supplies assets to a lending pool
- **`Borrow`** — Emitted when a user borrows assets against their collateral
- **`Repay`** — Emitted when a user repays borrowed assets
- **`LiquidationCall`** — Emitted when an undercollateralized position is liquidated
- **`Withdraw`** — Emitted when a user withdraws supplied assets

## Overview

### AAVE governance token

Use `lending::aave::governance::aavetokenv3` for the token's calls and events,
including `delegateByType` and `DelegateChanged`. Match the proxy address on
logs and verify which implementation was active at the target block. The
existing [AAVE token binding](../../tokens/erc20/AAVE.sol) is for `BridgeToken`.
Storage layout and packed balance decoding belong to the consumer.

[AaveTokenV3.json](governance/AaveTokenV3.json) contains the implementation's
complete ABI from the Blockscout record above. It matches the
[Sourcify exact match](https://sourcify.dev/server/v2/contract/1/0x5d4aa78b08bc7c530e21bf7447988b1be7991322?fields=abi,compilation)
for `src/AaveTokenV3.sol:AaveTokenV3`, compiled with Solidity `0.8.20+commit.a1b79de6`.
The SHA-256 of the deployed implementation bytecode is
`eca205b9d4e859f3e403f59b84689111be3420876a38206a9901e6b78abf71f6`.

### V3 Pool
The core lending pool contract handling all supply, borrow, repay, and liquidation operations. Supports efficiency mode (eMode) for correlated assets and isolation mode for new listings.

### AToken
Interest-bearing token representing a user's supply position. Balance automatically increases as interest accrues.

### VariableDebtToken
Token representing a user's variable-rate borrow position. Balance increases over time as interest accumulates.

### AaveOracle
Price oracle aggregating asset prices from Chainlink feeds for collateral and liquidation calculations.

### PoolAddressesProvider
Registry contract storing addresses of all Aave V3 protocol components for a given market.

## Links

- [Website](https://aave.com)
- [Docs](https://docs.aave.com)
- [GitHub](https://github.com/aave)
