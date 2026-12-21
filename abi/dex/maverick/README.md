# Maverick V2

The event extracts follow the [Maverick](https://www.mav.xyz/) V2 [factory](v2/Factory.json) and [pool](v2/Pool.json) interfaces.

| Contract | Address | Chain | Explorer |
| --- | --- | --- | --- |
| V2 factory | `0x0a7e848aca42d879ef06507fca0e7b33a0a63c1e` | Ethereum | [Etherscan](https://etherscan.io/address/0x0a7e848aca42d879ef06507fca0e7b33a0a63c1e#code) |
| V2 pool | `0xdf9c440111a17eafbecf5db37dd04c948e878878` | Ethereum | [Etherscan](https://etherscan.io/address/0xdf9c440111a17eafbecf5db37dd04c948e878878#code) |

The [factory interface](https://github.com/maverickprotocol/maverick-v2-examples/blob/68e4d2fe5b03a62738d47c39e241c78c072ec605/solidity/src/interfaces/IMaverickV2Factory.sol#L35-L47)
defines the ordered assets in `PoolCreated`. The
[pool interface](https://github.com/maverickprotocol/maverick-v2-examples/blob/68e4d2fe5b03a62738d47c39e241c78c072ec605/solidity/src/interfaces/IMaverickV2Pool.sol#L30)
defines `PoolSwap`. Its static request tuple holds amount, token A in,
exact output and the signed tick limit. Use the two trailing amounts for
executed quantities. These events have no indexed parameters. The sample
contracts lack explorer ABI verification. The tests check the published
interface against both receipts. See [deployment documentation](https://github.com/maverickprotocol/maverick-v2-examples#contract-addresses).
