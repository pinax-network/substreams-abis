# Fluid T1

These event extracts cover [Fluid](https://fluid.io/) [deployment](Factory.json) and [pool](Dex.json) logs.

| Contract | Address | Chain | Explorer |
| --- | --- | --- | --- |
| Dex factory | `0x91716c4eda1fb55e84bf8b4c7085f84285c19085` | Ethereum | [Etherscan](https://etherscan.io/address/0x91716c4eda1fb55e84bf8b4c7085f84285c19085#code) |
| Dex T1 | `0x836951eb21f3df98273517b7249dceff270d34bf` | Ethereum | [Etherscan](https://etherscan.io/address/0x836951eb21f3df98273517b7249dceff270d34bf#code) |

The factory emits `DexT1Deployed` through its
[deployment logic](https://github.com/Instadapp/fluid-contracts-public/blob/404d73f91e6806f881f8dabeb30494f93f9e99b7/contracts/protocols/dex/factory/deploymentLogics/poolT1Logic.sol#L140).
The declaration names token0 and token1 `supplyToken` and `borrowToken`.
The DEX address and both tokens are indexed. The pool's `Swap` event has
four non-indexed fields including the `swap0to1` boolean. Keep the emitted
native-asset sentinel intact. See [Fluid documentation](https://docs.fluid.io/).
