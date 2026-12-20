//! Existing event readers must preserve the typed values of canonical logs.
//! Exercise the stricter entry point against real pool and swap receipts.

mod common;

use common::check;

use substreams::hex;
use substreams_abis::dex::{
    pancakeswap::v3 as pancake,
    uniswap::{v2, v3, v4},
};
use substreams_abis::standard::erc20::events::Transfer;
use substreams_ethereum::pb::eth::v2::Log;

#[test]
fn dyorswap_v2_pair_and_swap() {
    // Unichain 17,011,263
    // https://uniscan.xyz/tx/0x8f78350a3ea14c35e9f786c291dbfe8d78af4d8d622d1348562592a56dd06c9f#eventlog
    let log = Log {
        address: hex!("6c86ab200661512fdbd27da4bb87df15609a2806").to_vec(),
        block_index: 9,
        topics: vec![
            hex!("0d3648bd0f6ba80134a33ba9275ac585d9d315f0ad8355cddefde31afa28d0e9").to_vec(),
            hex!("0000000000000000000000004200000000000000000000000000000000000006").to_vec(),
            hex!("000000000000000000000000fe713ea2832575d963a4d702c5554d4d8721c8f5").to_vec(),
        ],
        data: hex!(
            "000000000000000000000000fc950e4676f44269fdb60f70512608ac4c2792f1"
            "00000000000000000000000000000000000000000000000000000000000000ed"
        )
        .to_vec(),
        ..Default::default()
    };
    let created = check(
        &log,
        v2::factory::events::PairCreated::match_and_decode_strict,
        &[1, 2],
        &[0],
    );
    assert_eq!(
        created.token0,
        hex!("4200000000000000000000000000000000000006")
    );
    assert_eq!(
        created.token1,
        hex!("fe713ea2832575d963a4d702c5554d4d8721c8f5")
    );

    // Unichain 66,892,105
    // https://uniscan.xyz/tx/0x4634cb079e18a5e912c1131487d8b549f28eaaed7249d49a8668fc10e4351a3c#eventlog
    let log = Log {
        address: hex!("fc950e4676f44269fdb60f70512608ac4c2792f1").to_vec(),
        block_index: 15,
        topics: vec![
            hex!("d78ad95fa46c994b6551d0da85fc275fe613ce37657fb8d5e3d130840159d822").to_vec(),
            hex!("00000000000000000000000027c52abeea146737c72e699d0dacdc1cb9e29cec").to_vec(),
            hex!("00000000000000000000000027c52abeea146737c72e699d0dacdc1cb9e29cec").to_vec(),
        ],
        data: hex!(
            "0000000000000000000000000000000000000000000000000000000000000000"
            "000000000000000000000000000000000000000000000005afffc20a4477f323"
            "000000000000000000000000000000000000000000000000000001979f458843"
            "0000000000000000000000000000000000000000000000000000000000000000"
        )
        .to_vec(),
        ..Default::default()
    };
    assert_eq!(created.pair, log.address);
    let swap = check(
        &log,
        v2::pair::events::Swap::match_and_decode_strict,
        &[1, 2],
        &[],
    );
    assert_eq!(swap.amount0_in, 0);
    assert_eq!(swap.amount1_in.to_string(), "104915788793600537379");
    assert_eq!(swap.amount0_out, 1_750_723_823_683u64);
    assert_eq!(swap.amount1_out, 0);
}

#[test]
fn slipstream_v3_swap() {
    // Unichain 66,892,055
    // https://uniscan.xyz/tx/0x19771c5ebdabcc51a07febf5bb140b542ba52d2d229afef86235bd8891d388ec#eventlog
    let log = Log {
        address: hex!("5438e884c621d5db08fa605b53ca04c5b33a623a").to_vec(),
        block_index: 54,
        topics: vec![
            hex!("c42079f94a6350d7e6235f29174924f928cc2ac818eb64fed8004e115fbcca67").to_vec(),
            hex!("00000000000000000000000027c52abeea146737c72e699d0dacdc1cb9e29cec").to_vec(),
            hex!("00000000000000000000000027c52abeea146737c72e699d0dacdc1cb9e29cec").to_vec(),
        ],
        data: hex!(
            "0000000000000000000000000000000000000000000000000000000000010d2b"
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffd6d1f10a206a"
            "00000000000000000000000000000000000063f25132af568068e04f5d317ee2"
            "0000000000000000000000000000000000000000000000000000006a93bdc679"
            "00000000000000000000000000000000000000000000000000000000000318fe"
        )
        .to_vec(),
        ..Default::default()
    };
    let swap = check(
        &log,
        v3::pool::events::Swap::match_and_decode_strict,
        &[1, 2],
        &[2, 3, 4],
    );
    assert_eq!(swap.amount0, 68_907);
    assert_eq!(swap.amount1, -45_277_796_229_014i64);
    assert_eq!(swap.tick, 203_006);
    // Flip the int24 sign bit while keeping positive extension bytes.
    let mut malformed = log;
    malformed.data[4 * 32 + 29] ^= 0x80;
    assert!(v3::pool::events::Swap::match_and_decode_strict(&malformed).is_none());
}

#[test]
fn uniswap_v4_initialization_and_zero_amount_anchor() {
    // Unichain 25,219,201
    // https://uniscan.xyz/tx/0xe823802290145461cca891c71d4b52e43697663ff072df95d00de62a93594757#eventlog
    let log = Log {
        address: hex!("1f98400000000000000000000000000000000004").to_vec(),
        block_index: 15,
        topics: vec![
            hex!("dd466e674ea557f56295e2d0218a125ea4b4f0f6f3307b95f85e6110838d6438").to_vec(),
            hex!("e97d693d41eeab488bedbfbebcfee35627a3ac07108982cfb867ff1516b48fe5").to_vec(),
            hex!("000000000000000000000000078d782b760474a361dda0af3839290b0ef57ad6").to_vec(),
            hex!("0000000000000000000000009151434b16b9763660705744891fa906f660ecc5").to_vec(),
        ],
        data: hex!(
            "000000000000000000000000000000000000000000000000000000000000000a"
            "0000000000000000000000000000000000000000000000000000000000000001"
            "000000000000000000000000b5c643879006742699d1cc2581c28f177963a8a8"
            "0000000000000000000000000000000000000001000000000000000000000000"
            "0000000000000000000000000000000000000000000000000000000000000000"
        )
        .to_vec(),
        ..Default::default()
    };
    let init = check(
        &log,
        v4::poolmanager::events::Initialize::match_and_decode_strict,
        &[2, 3],
        &[0, 1, 2, 3, 4],
    );
    assert_eq!(
        init.currency0,
        hex!("078d782b760474a361dda0af3839290b0ef57ad6")
    );
    assert_eq!(
        init.currency1,
        hex!("9151434b16b9763660705744891fa906f660ecc5")
    );
    assert_eq!(init.hooks, hex!("b5c643879006742699d1cc2581c28f177963a8a8"));

    // Unichain 66,892,119
    // https://uniscan.xyz/tx/0xfae9a5df9b083b258e400add02172d0ad02aa09e3200947c5751282b9495c275#eventlog
    let log = Log {
        address: hex!("1f98400000000000000000000000000000000004").to_vec(),
        block_index: 22,
        topics: vec![
            hex!("40e9cecb9f5f1f1c5b9c97dec2917b7ee92e57ba5563708daca94dd84ad7112f").to_vec(),
            hex!("e97d693d41eeab488bedbfbebcfee35627a3ac07108982cfb867ff1516b48fe5").to_vec(),
            hex!("0000000000000000000000008d4b3150b8671dd3057e0e68cfd18731df36c612").to_vec(),
        ],
        data: hex!(
            "0000000000000000000000000000000000000000000000000000000000000000"
            "0000000000000000000000000000000000000000000000000000000000000000"
            "0000000000000000000000000000000000000001000000000000000000000000"
            "0000000000000000000000000000000000000000000000000000000000000000"
            "0000000000000000000000000000000000000000000000000000000000000000"
            "000000000000000000000000000000000000000000000000000000000000000a"
        )
        .to_vec(),
        ..Default::default()
    };
    let swap = check(
        &log,
        v4::poolmanager::events::Swap::match_and_decode_strict,
        &[2],
        &[0, 1, 2, 3, 4, 5],
    );
    assert_eq!(init.id, swap.id);
    assert_eq!(swap.amount0, 0);
    assert_eq!(swap.amount1, 0);
    assert_eq!(swap.fee, 10);
}

#[test]
fn pancakeswap_v3_creation_and_extended_swap() {
    // BSC 26,970,848
    // https://bscscan.com/tx/0xbed617f015bfb62692bee94b023a77ccfce4d7f8dc7e1ec0fdd38609cc08de91#eventlog
    let log = Log {
        address: hex!("0bfbcf9fa4f9c56b0f40a671ad40e0805a091865").to_vec(),
        block_index: 165,
        topics: vec![
            hex!("783cca1c0412dd0d695e784568c96da2e9c22ff989357a2e8b1d9b2b4e6b7118").to_vec(),
            hex!("00000000000000000000000055d398326f99059ff775485246999027b3197955").to_vec(),
            hex!("000000000000000000000000bb4cdb9cbd36b01bd1cbaebf2de08d9173bc095c").to_vec(),
            hex!("00000000000000000000000000000000000000000000000000000000000001f4").to_vec(),
        ],
        data: hex!(
            "000000000000000000000000000000000000000000000000000000000000000a"
            "00000000000000000000000036696169c63e42cd08ce11f5deebbcebae652050"
        )
        .to_vec(),
        ..Default::default()
    };
    let created = check(
        &log,
        pancake::factory::events::PoolCreated::match_and_decode_strict,
        &[1, 2, 3],
        &[0, 1],
    );
    assert_eq!(
        created.token0,
        hex!("55d398326f99059ff775485246999027b3197955")
    );
    assert_eq!(
        created.token1,
        hex!("bb4cdb9cbd36b01bd1cbaebf2de08d9173bc095c")
    );
    assert_eq!(created.fee, 500);
    assert_eq!(created.tick_spacing, 10);

    // BSC 140,478,678
    // https://bscscan.com/tx/0x9b7af427f492fba96146e164b786866e6565430685ebaeaa8bffd8627e0d7d91#eventlog
    let log = Log {
        address: hex!("36696169c63e42cd08ce11f5deebbcebae652050").to_vec(),
        block_index: 24,
        topics: vec![
            hex!("19b47279256b2a23a1665c810c8d55a1758940ee09377d4f8d26497a3577dc83").to_vec(),
            hex!("00000000000000000000000000000000a40197c90c8f51858012324ad0592fc0").to_vec(),
            hex!("000000000000000000000000000000000a01ea06f8b3a01319bbaa2cb2453a3c").to_vec(),
        ],
        data: hex!(
            "ffffffffffffffffffffffffffffffffffffffffffffffb12d1eef033972614b"
            "0000000000000000000000000000000000000000000000002cd578259b572b40"
            "00000000000000000000000000000000000000000c10d44a52710a866ba747bd"
            "000000000000000000000000000000000000000000002e5364024b36304aac51"
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff1154"
            "0000000000000000000000000000000000000000000000000000000000000000"
            "0000000000000000000000000000000000000000000000000001f37fdcefbdab"
        )
        .to_vec(),
        ..Default::default()
    };
    assert_eq!(created.pool, log.address);
    let swap = check(
        &log,
        pancake::pool::events::Swap::match_and_decode_strict,
        &[1, 2],
        &[2, 3, 4, 5, 6],
    );
    assert_eq!(swap.amount0.to_string(), "-1454041483044918763189");
    assert_eq!(swap.amount1, 3_230_620_410_623_503_168u64);
    assert_eq!(swap.tick, -61_100);
    assert_eq!(swap.protocol_fees_token0, 0);
    assert_eq!(swap.protocol_fees_token1, 549_205_469_805_995u64);
}

#[test]
fn usdc_transfer_to_the_erc4626_hook() {
    // Unichain 66,897,252
    // https://uniscan.xyz/tx/0x7880405e5269e45030b6242e5ab3e4adfbf037f08fea8c1f5ccbe571014bb85c#eventlog
    let log = Log {
        address: hex!("078d782b760474a361dda0af3839290b0ef57ad6").to_vec(),
        block_index: 43,
        topics: vec![
            hex!("ddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef").to_vec(),
            hex!("0000000000000000000000001f98400000000000000000000000000000000004").to_vec(),
            hex!("000000000000000000000000c92338e0713a1f38d06b77976e6bdd1928734888").to_vec(),
        ],
        data: hex!("00000000000000000000000000000000000000000000000000000000006a0bb0").to_vec(),
        ..Default::default()
    };
    let transfer = check(&log, Transfer::match_and_decode_strict, &[1, 2], &[]);
    assert_eq!(
        transfer.from,
        hex!("1f98400000000000000000000000000000000004")
    );
    assert_eq!(
        transfer.to,
        hex!("c92338e0713a1f38d06b77976e6bdd1928734888")
    );
    assert_eq!(transfer.value, 6_949_808);
}
