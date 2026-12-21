# Algebra

The [Algebra](https://algebra.finance/) event extracts cover two [factory](Factory.json) layouts and the [pool swap](Pool.json) with fee fields.

| Contract | Address | Chain | Explorer |
| --- | --- | --- | --- |
| Supernova factory | `0x44b7fbd4d87149efa5347c451e74b9fd18e89c55` | Ethereum | [Etherscan](https://etherscan.io/address/0x44b7fbd4d87149efa5347c451e74b9fd18e89c55#code) |
| Custom pool | `0xde758db54c1b4a87b06b34b30ef0a710dc35388f` | Ethereum | [Etherscan](https://etherscan.io/address/0xde758db54c1b4a87b06b34b30ef0a710dc35388f#code) |
| Pair factory | `0xfb8ed3485efa29a0e4bed93351dd51b59fc4b0f0` | Ethereum | [Etherscan](https://etherscan.io/address/0xfb8ed3485efa29a0e4bed93351dd51b59fc4b0f0#code) |
| Pair pool | `0x915fd34cadd63907b51eb64dddc2eadd114a0bed` | Ethereum | [Etherscan](https://etherscan.io/address/0x915fd34cadd63907b51eb64dddc2eadd114a0bed#code) |

`CustomPool` indexes the deployer before token0 and token1. `Pool` only
indexes the two tokens. In both events the pool address is in data.
Choose the swap reader separately. The sampled custom pool uses the existing
`dex::uniswap::v3::pool::events::Swap` layout. The second pool emits the
[nine-field Swap](https://github.com/cryptoalgebra/Algebra/blob/master/src/core/contracts/interfaces/pool/IAlgebraPoolEvents.sol#L64-L74)
with two trailing `uint24` fee fields, read by `dex::algebra::pool::events::Swap`.
See the [Algebra documentation](https://docs.algebra.finance/).
