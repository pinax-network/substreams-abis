//! Unichain (chain 130) receipt logs, with block-wide log indices.

mod common;

use common::check;
use substreams::hex;
use substreams_abis::dex::{
    erc4626_hook::erc4626hook::events::HookSwap, eulerswap::v1::eulerswap::events::Swap,
    velodrome::slipstream::clfactory::events::PoolCreated,
};
use substreams_ethereum::pb::eth::v2::Log;

#[test]
fn slipstream_indexes_signed_tick_spacing_after_the_tokens() {
    // Unichain 9,931,593
    // https://uniscan.xyz/tx/0x484f3df955f08e55ddde343c34ed6ba1b02e7d1e28053493f3baf4ab0e92b48e#eventlog
    let mut log = Log {
        address: hex!("04625b046c69577efc40e6c0bb83cdbafab5a55f").to_vec(),
        block_index: 1,
        topics: vec![
            hex!("ab0d57f0df537bb25e80245ef7748fa62353808c54d6e528a9dd20887aed9ac2").to_vec(),
            hex!("000000000000000000000000078d782b760474a361dda0af3839290b0ef57ad6").to_vec(),
            hex!("0000000000000000000000004200000000000000000000000000000000000006").to_vec(),
            hex!("0000000000000000000000000000000000000000000000000000000000000064").to_vec(),
        ],
        data: hex!("0000000000000000000000005438e884c621d5db08fa605b53ca04c5b33a623a").to_vec(),
        ..Default::default()
    };
    let event = check(&log, PoolCreated::match_and_decode_strict, &[1, 2, 3], &[0]);
    assert_eq!(
        event.token0,
        hex!("078d782b760474a361dda0af3839290b0ef57ad6")
    );
    assert_eq!(
        event.token1,
        hex!("4200000000000000000000000000000000000006")
    );
    assert_eq!(event.tick_spacing, 100);
    assert_eq!(event.pool, hex!("5438e884c621d5db08fa605b53ca04c5b33a623a"));

    // Synthetic int24. Negative spacing is ABI-valid even if a venue forbids it.
    log.topics[3].fill(0xff);
    assert_eq!(
        PoolCreated::match_and_decode_strict(&log)
            .unwrap()
            .tick_spacing,
        -1
    );
    log.topics[3][29] = 0x7f; // Padding no longer matches the sign bit.
    assert!(PoolCreated::match_and_decode_strict(&log).is_none());
}

#[test]
fn eulerswap_separates_indexed_recipient_and_reserves_from_trade_amounts() {
    // Unichain 66,892,119
    // https://uniscan.xyz/tx/0xfae9a5df9b083b258e400add02172d0ad02aa09e3200947c5751282b9495c275#eventlog
    let log = Log {
        address: hex!("b5c643879006742699d1cc2581c28f177963a8a8").to_vec(),
        block_index: 21,
        topics: vec![
            hex!("4813b0ad1586a6c47f088a07b488c1eadc58e7e7a9c3f1a71b3f33c5379133aa").to_vec(),
            hex!("0000000000000000000000008d4b3150b8671dd3057e0e68cfd18731df36c612").to_vec(),
            hex!("0000000000000000000000001f98400000000000000000000000000000000004").to_vec(),
        ],
        data: hex!(
            "0000000000000000000000000000000000000000000000000000000000000000"
            "00000000000000000000000000000000000000000000000000000000013af921"
            "00000000000000000000000000000000000000000000000000000000013ac1bc"
            "0000000000000000000000000000000000000000000000000000000000000000"
            "000000000000000000000000000000000000000000000000000000001b46e3e5"
            "000000000000000000000000000000000000000000000000000000005be9e97d"
        )
        .to_vec(),
        ..Default::default()
    };
    let event = check(&log, Swap::match_and_decode_strict, &[1, 2], &[4, 5]);
    assert_eq!(
        event.sender,
        hex!("8d4b3150b8671dd3057e0e68cfd18731df36c612")
    );
    assert_eq!(event.to, hex!("1f98400000000000000000000000000000000004"));
    assert_eq!(event.amount0_in, 0);
    assert_eq!(event.amount1_in, 20_642_081);
    assert_eq!(event.amount0_out, 20_627_900);
    assert_eq!(event.amount1_out, 0);
    assert_eq!(event.reserve0, 457_630_693);
    assert_eq!(event.reserve1, 1_542_056_317);

    for reserve in [4, 5] {
        let mut bad = log.clone();
        bad.data[reserve * 32 + 17] = 1; // First bit above uint112.
        assert!(Swap::match_and_decode_strict(&bad).is_none());
    }
}

#[test]
fn erc4626_hook_keeps_the_full_pool_id_signed_deltas_and_unsigned_fees() {
    // Unichain 66,897,252
    // https://uniscan.xyz/tx/0x7880405e5269e45030b6242e5ab3e4adfbf037f08fea8c1f5ccbe571014bb85c#eventlog
    let mut log = Log {
        address: hex!("c92338e0713a1f38d06b77976e6bdd1928734888").to_vec(),
        block_index: 72,
        topics: vec![
            hex!("365f10e9e7ce45d7acfd986c42e0b666f8af282e440e6dafc78c1f2b2f786760").to_vec(),
            hex!("bed85e8e08c0494d070850b24a2bd7de870fd9e7df3227fd7ddf9c713b3e1edb").to_vec(),
            hex!("000000000000000000000000fd8a0154dbb4169c3b77707854223ccfc2733bd7").to_vec(),
        ],
        data: hex!(
            "00000000000000000000000000000000000000000000000000000000006a0bb0"
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffff95ddc0"
            "0000000000000000000000000000000000000000000000000000000000000000"
            "0000000000000000000000000000000000000000000000000000000000000000"
        )
        .to_vec(),
        ..Default::default()
    };
    let event = check(&log, HookSwap::match_and_decode_strict, &[2], &[0, 1, 2, 3]);
    assert_eq!(
        event.pool_id,
        hex!("bed85e8e08c0494d070850b24a2bd7de870fd9e7df3227fd7ddf9c713b3e1edb")
    );
    assert_eq!(
        event.sender,
        hex!("fd8a0154dbb4169c3b77707854223ccfc2733bd7")
    );
    assert_eq!(event.amount0, 6_949_808);
    assert_eq!(event.amount1, -6_955_584);
    assert_eq!(event.hook_l_pfee_amount0, 0);
    assert_eq!(event.hook_l_pfee_amount1, 0);

    for word in 0..4 {
        let mut bad = log.clone();
        bad.data[word * 32 + 15] ^= 1;
        assert!(HookSwap::match_and_decode_strict(&bad).is_none());
    }
    for delta in [0, 1] {
        let mut bad = log.clone();
        bad.data[delta * 32 + 16] ^= 0x80; // Flip only the int128 sign bit.
        assert!(HookSwap::match_and_decode_strict(&bad).is_none());
    }

    // Synthetic fees distinguish the last two words and exercise unsigned width.
    log.data[80..96].fill(0xff);
    log.data[127] = 2;
    let event = HookSwap::match_and_decode_strict(&log).unwrap();
    assert_eq!(event.hook_l_pfee_amount0, u128::MAX);
    assert_eq!(event.hook_l_pfee_amount1, 2);
}

#[test]
fn classic_velodrome_uses_the_factory_tokens_and_indexed_stable_flag() {
    use substreams_abis::dex::velodrome::{
        pool::events::Swap as ClassicSwap, poolfactory::events::PoolCreated as Classic,
    };
    // Unichain block 10529342
    // https://uniscan.xyz/tx/0xaf5794f129fea824c0452caa8ff16c9191c9f60615fde199b1ca956ca11dc837#eventlog
    let mut creation = Log {
        address: hex!("31832f2a97fd20664d76cc421207669b55ce4bc0").to_vec(),
        block_index: 3,
        topics: vec![
            hex!("2128d88d14c80cb081c1252a5acff7a264671bf199ce226b53788fb26065005e").to_vec(),
            hex!("000000000000000000000000078d782b760474a361dda0af3839290b0ef57ad6").to_vec(),
            hex!("0000000000000000000000004200000000000000000000000000000000000006").to_vec(),
            hex!("0000000000000000000000000000000000000000000000000000000000000000").to_vec(),
        ],
        data: hex!("00000000000000000000000013a6bc52c243a809394f3f656606213aebd3e84d0000000000000000000000000000000000000000000000000000000000000001").to_vec(),
        ..Default::default()
    };
    // Unichain block 66892113
    // https://uniscan.xyz/tx/0x2370aaabb59d942504edda39e22744de231f526a70c569bf18729edc22880cb3#eventlog
    let swap = Log {
        address: hex!("13a6bc52c243a809394f3f656606213aebd3e84d").to_vec(),
        block_index: 113,
        topics: vec![
            hex!("b3e2773606abfd36b5bd91394b3a54d1398336c65005baf7bf7a05efeffaf75b").to_vec(),
            hex!("00000000000000000000000027c52abeea146737c72e699d0dacdc1cb9e29cec").to_vec(),
            hex!("00000000000000000000000027c52abeea146737c72e699d0dacdc1cb9e29cec").to_vec(),
        ],
        data: hex!("0000000000000000000000000000000000000000000000000000000000003d83000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000096b40208aa1").to_vec(),
        ..Default::default()
    };

    let pool = check(
        &creation,
        Classic::match_and_decode_strict,
        &[1, 2, 3],
        &[0],
    );
    assert_eq!(
        pool.token0,
        hex!("078d782b760474a361dda0af3839290b0ef57ad6")
    );
    assert_eq!(
        pool.token1,
        hex!("4200000000000000000000000000000000000006")
    );
    assert_eq!(pool.pool, swap.address);
    assert!(!pool.stable);
    assert!(PoolCreated::match_and_decode_strict(&creation).is_none());
    creation.topics[3][31] = 2;
    assert!(Classic::match_and_decode_strict(&creation).is_none());
    let trade = check(&swap, ClassicSwap::match_and_decode_strict, &[1, 2], &[]);
    assert_eq!(trade.amount0_in.to_string(), "15747");
    assert_eq!(trade.amount1_out.to_string(), "10356242025121");
    assert_eq!(trade.amount0_out.to_string(), "0");
    assert_eq!(trade.amount1_in.to_string(), "0");
}
