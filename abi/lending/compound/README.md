# Compound

Algorithmic money market protocol enabling permissionless lending and borrowing of crypto assets. V3 (Comet) uses a single-asset borrow model.

## Contracts

| Contract | Address | Chain | Explorer |
|----------|---------|-------|----------|
| V2 cUSDC (CErc20) | `0x39AA39c021dfbaE8faC545936693aC917d5E7563` | Ethereum | [Blockscout](https://eth.blockscout.com/api/v2/smart-contracts/0x39AA39c021dfbaE8faC545936693aC917d5E7563) |
| V2 cETH (CEther) | `0x4Ddc2D193948926D02f9B1fE9e1daa0718270ED5` | Ethereum | [Blockscout](https://eth.blockscout.com/api/v2/smart-contracts/0x4Ddc2D193948926D02f9B1fE9e1daa0718270ED5) |
| Comet (USDC) | Various deployments | Ethereum | — |

## V2 cTokens

Use `lending::compound::v2::cerc20` for [cUSDC](v2/CErc20.json) and
`lending::compound::v2::cether` for [cETH](v2/CEther.json). cUSDC accepts
`mint(uint256)` and cETH accepts payable `mint()`. The `Mint` event carries
both the underlying amount and the cTokens issued. These 2019 deployments
emit `AccrueInterest(interestAccumulated, borrowIndex, totalBorrows)`.
Later contracts that also emit `cashPrior` require a different event binding.

Both ABIs come from Compound's pinned
[mainnet ABI registry](https://github.com/compound-finance/compound-protocol/blob/a3214f67b73310d547e00fc578e8355911c9d376/networks/mainnet-abi.json)
using keys `cUSDC` and `cETH` and the corresponding
[deployment addresses](https://github.com/compound-finance/compound-protocol/blob/a3214f67b73310d547e00fc578e8355911c9d376/networks/mainnet.json).
Removing the registry's extra `signature` annotations leaves the full ABI
for each contract. Both match the Blockscout ABIs above after sorting the
entries, with Solidity `0.5.8+commit.23d335f2`. The constructor tests use the
original deployment arguments from those records.

## V3 Key Events

- **`Supply`** — Emitted when a user supplies the base asset (e.g., USDC)
- **`SupplyCollateral`** — Emitted when a user supplies collateral assets
- **`Withdraw`** — Emitted when a user withdraws the base asset
- **`WithdrawCollateral`** — Emitted when a user withdraws collateral
- **`AbsorbCollateral`** — Emitted during liquidation when collateral is absorbed

## Overview

### Comet (USDC)
The Compound V3 core contract for the USDC market. Unlike V2's multi-asset model, each Comet deployment focuses on a single borrowable asset with multiple collateral types, simplifying risk management.

## Links

- [Website](https://compound.finance)
- [Docs](https://docs.compound.finance)
- [GitHub](https://github.com/compound-finance)
