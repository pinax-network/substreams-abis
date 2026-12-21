# Metric OMM

[Metric](https://metric.xyz/) pool contracts can emit several bin updates for one trade. The event extracts cover [factory creation](Factory.json) and the [terminal swap](Pool.json).

| Contract | Address | Chain | Explorer |
| --- | --- | --- | --- |
| MetricOmmPoolFactory | `0x2a53833cc95548cf52c7b159110e22d3a9018f32` | Ethereum | [Etherscan](https://etherscan.io/address/0x2a53833cc95548cf52c7b159110e22d3a9018f32#code) |
| MetricOmmPool | `0xaef2ad7abb651945e6d24276715f25bded0ad41e` | Ethereum | [Etherscan](https://etherscan.io/address/0xaef2ad7abb651945e6d24276715f25bded0ad41e#code) |

`PoolCreated` indexes the pool address and both assets. It also contains
extension addresses, a six-word tuple and two arrays of bin data.
The [Swap event](https://github.com/Metricxyz/pool-contracts/blob/ddf8ae0cdb2ad0041c3ff3aebc200cf488d5b0d3/contracts/interfaces/IMetricOmmPool/IMetricOmmPoolActions.sol#L46-L66)
preserves three packed words. In `amount_deltas`, the signed high and low
128-bit halves represent token0 and token1. A positive value means the pool
received that asset. Count this event once and exclude intermediate
`BinSwapped` updates. See [SDK documentation](https://github.com/Metricxyz/sdk).
