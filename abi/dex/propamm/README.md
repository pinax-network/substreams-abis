# IPropAMM

The [Goliath contract](https://etherscan.io/address/0x4367985a63063fc970b009c6e599e9225181f551#code)
implements the [venue interface](https://lambdaclass.github.io/propamm-docs/router/contract).
Its [Ethereum deployment](https://etherscan.io/tx/0xc37129fb0e40437f476db0e5765c4cce2cf04a2946ce2306e011177518b8f38b)
succeeded at block 26,122,996.

In the [sample receipt](https://etherscan.io/tx/0xca85f2f84457b08c2df7945a8407405d28ea9d067412095c8e2a3cbe8f16492d#eventlog),
logs 2544 and 2545 show WETH moving into the vault and USDC going to the
recipient before log 2546. Another venue emits the same event at 2549.
Verify the emitter independently. The vault for a pair can change without a
creation log. Neither a token pair nor the venue address is a stable vault ID.
