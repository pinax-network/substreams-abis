# ERC-4626 asset-to-asset hook

This [Uniswap V4 hook](https://developers.uniswap.org/docs/protocols/v4/concepts/hooks)
converts underlying assets to and from vault wrappers during a swap. Its
[event-only ABI](ERC4626Hook.json) contains the verified deployment's
`HookSwap`. Other hooks can emit the [same event](https://github.com/OpenZeppelin/uniswap-hooks/blob/master/src/interfaces/IHookEvents.sol).
The [ERC-4626 standard](https://eips.ethereum.org/EIPS/eip-4626) defines the
vault interface separately.

| Contract | Address | Chain | Explorer |
| --- | --- | --- | --- |
| AssetToAssetSwapHookForERC4626 | `0xc92338e0713a1f38d06b77976e6bdd1928734888` | Unichain (130) | [Uniscan](https://uniscan.xyz/address/0xc92338e0713a1f38d06b77976e6bdd1928734888#code) |

`dex::erc4626_hook::erc4626hook::events::HookSwap` reads the indexed pool ID
and sender, two signed `int128` amounts and two unsigned `uint128` LP fees.
Verify the hook address and pool ID against the PoolManager's
[Initialize log](https://uniscan.xyz/tx/0x0af74f9f2c58a04f408f2989aae0891fbfa5afaecac2892684094c0fe17c48ed#eventlog).

**Keep both signs as emitted.** In the verified contract's `_beforeSwap`,
the input is positive for exact-input swaps and negative for exact-output
swaps. The output has the opposite sign. Establish direction separately.
In [this receipt](https://uniscan.xyz/tx/0x7880405e5269e45030b6242e5ab3e4adfbf037f08fea8c1f5ccbe571014bb85c#eventlog),
log 43 transfers 6,949,808 raw units of currency 0 from the manager to the
hook. Log 72 reports `amount0 = 6949808` and `amount1 = -6955584`.
