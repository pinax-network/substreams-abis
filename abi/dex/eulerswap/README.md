# EulerSwap v1

An [EulerSwap](https://www.euler.finance/) pool can trade directly or act
as a Uniswap V4 hook. The [event-only ABI](v1/EulerSwap.json) contains the
verified implementation's [v1 Swap event](https://github.com/euler-xyz/euler-swap/blob/eulerswap-1.0/src/Events.sol).

| Contract | Address | Chain | Explorer |
| --- | --- | --- | --- |
| Pool and hook (minimal proxy) | `0xb5c643879006742699d1cc2581c28f177963a8a8` | Unichain (130) | [Uniscan](https://uniscan.xyz/address/0xb5c643879006742699d1cc2581c28f177963a8a8#code) |
| EulerSwap implementation | `0xd91b0bfaca4691e6aca7e0e83d9b7f8917989a03` | Unichain (130) | [Uniscan](https://uniscan.xyz/address/0xd91b0bfaca4691e6aca7e0e83d9b7f8917989a03#code) |

Use `dex::eulerswap::v1::eulerswap::events::Swap` on the **proxy** log.
The proxy points to the implementation above. Both explorer entries expose
the same ABI. `sender` and `to` are indexed. The four unsigned amounts
describe the trade and the two trailing `uint112` values are the new
reserves. For [this hook swap](https://uniscan.xyz/tx/0xfae9a5df9b083b258e400add02172d0ad02aa09e3200947c5751282b9495c275#eventlog)
the recipient is the PoolManager and the hook reports input after fees.

See [Euler documentation](https://docs.euler.finance/) for protocol context.
