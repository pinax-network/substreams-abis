# DODO

Proactive Market Maker (PMM) DEX that uses oracle-guided pricing to provide better liquidity and reduce impermanent loss.

## Contracts

| Contract | Address | Chain | Explorer |
|----------|---------|-------|----------|
| DPP factory | `0x5336ede8f971339f6c0e304c66ba16f1296a2fbe` | Ethereum | [Etherscan](https://etherscan.io/address/0x5336ede8f971339f6c0e304c66ba16f1296a2fbe#code) |
| DPP clone | `0x78b20cdff084bf2d57fd703179174c8842600727` | Ethereum | [Etherscan](https://etherscan.io/address/0x78b20cdff084bf2d57fd703179174c8842600727#code) |
| DSP factory | `0x6fddb76c93299d985f4d3fc7ac468f9a168577a4` | Ethereum | [Etherscan](https://etherscan.io/address/0x6fddb76c93299d985f4d3fc7ac468f9a168577a4#code) |
| DSP clone | `0x3058ef90929cb8180174d74c507176cca6835d73` | Ethereum | [Etherscan](https://etherscan.io/address/0x3058ef90929cb8180174d74c507176cca6835d73#code) |
| DVM factory | `0x72d220ce168c4f361dd4dee5d826a01ad8598f6c` | Ethereum | [Etherscan](https://etherscan.io/address/0x72d220ce168c4f361dd4dee5d826a01ad8598f6c#code) |
| DVM clone | `0x024617bd31fa2298d5def5412d0386838a855191` | Ethereum | [Etherscan](https://etherscan.io/address/0x024617bd31fa2298d5def5412d0386838a855191#code) |
| V2 Pool (DVM) | `0x2BBD66fC4898242BDBD2583BBe1d76E8b8f71445` | Ethereum | [Etherscan](https://etherscan.io/address/0x2BBD66fC4898242BDBD2583BBe1d76E8b8f71445) |
| V2 RouteProxy | Various deployments | Ethereum | — |

## Ethereum pool discovery

[NewDPP](v2/DPPFactory.json), [NewDSP](v2/DSPFactory.json) and
[NewDVM](v2/DVMFactory.json) carry the base token, quote token, creator and
pool in data. The three sample pools emit the same six-word
[DODOSwap](v2/Pool.json) event. Keep route summaries separate.

At the [recorded blocks](../../../tests/fixtures/ethereum_dex.rs), the
minimal proxies pointed to the [DSP](https://etherscan.io/address/0xfa6ae0942177e41a40f8f01eed98d1200b66544d#code),
[DVM](https://etherscan.io/address/0x3a64ec3606ff7310e8fad6fcc008e39705fb496d#code)
and [DPP](https://etherscan.io/address/0x89fd5811a6d1196cbcf7ea8c4284e00ae5cb337c#code)
implementations. DSP and DVM expose the matching ABI. The DPP implementation
source is unverified on Etherscan. Its receipt demonstrates layout compatibility
only. Check [pool discovery](https://docs.dodoex.io/en/developer/data/how-to-find-all-the-dodo-pools)
and the active implementation before attributing a venue.

## Key Events

### V2 Pool
- **`DODOSwap`** — Emitted on each swap within a DODO V2 pool (fromToken, toToken, fromAmount, toAmount, trader, receiver)
- **`DODOFlashLoan`** — Emitted for flash loan operations
- **`BuyShares`** / **`SellShares`** — Liquidity provision and withdrawal
- **`Burn`** / **`Mint`** — LP token burn and mint events

### V2 RouteProxy
- **`OrderHistory`** — Emitted for each swap routed through the DODO aggregator
- **`OwnershipTransferred`** — Emitted when contract ownership changes

## Overview

### V2 Pool
The DODO V2 Pool contract (DVM — DODO Vending Machine) implements the PMM algorithm for individual trading pairs. Each pool holds two tokens and provides swap, flash loan, and liquidity management functionality. The `DODOSwap` event is the primary event for tracking trades.

### V2 RouteProxy
The DODO V2 routing proxy that aggregates liquidity across DODO pools and external sources to find optimal swap paths for users.

## Links

- [Website](https://dodoex.io)
- [Docs](https://docs.dodoex.io)
- [GitHub](https://github.com/DODOEX)
