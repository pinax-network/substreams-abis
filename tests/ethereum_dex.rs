//! Match each mainnet swap to the creator's original event, including the
//! full pool ID for vault swaps. Both public decoding paths must agree.
mod common;
#[path = "fixtures/ethereum_dex.rs"]
mod logs;

use common::check;
use substreams::hex;
use substreams_abis::dex::{
    algebra::{
        factory::events::{CustomPool, Pool},
        pool::events::Swap as AlgebraSwap,
    },
    balancer::{
        v1::{bfactory::events::LogNewPool, bpool::events::LogSwap},
        v2::vault::events::{PoolRegistered, Swap as VaultSwap, TokensRegistered},
    },
    curvefi::{
        cryptoswapng::events::TokenExchange, tricryptofactory::events::TricryptoPoolDeployed,
        twocryptofactory::events::TwocryptoPoolDeployed,
    },
    dodo::v2::{
        dppfactory::events::NewDpp, dspfactory::events::NewDsp, dvmfactory::events::NewDvm,
        pool::events::DodoSwap,
    },
    fluid::{dex::events::Swap as FluidSwap, factory::events::DexT1Deployed},
    maverick::v2::{factory::events::PoolCreated as MaverickCreated, pool::events::PoolSwap},
    metric::{factory::events::PoolCreated as MetricCreated, pool::events::Swap as MetricSwap},
    uniswap::v3::pool::events::Swap as V3Swap,
};

const USDC: [u8; 20] = hex!("a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48");
const USDT: [u8; 20] = hex!("dac17f958d2ee523a2206206994597c13d831ec7");
const WETH: [u8; 20] = hex!("c02aaa39b223fe8d0a0e5c4f27ead9083c756cc2");
const AAVE: [u8; 20] = hex!("7fc66500c84a76ad7e9c93437bfc5ac33e2ddae9");

#[test]
fn algebra_distinguishes_custom_pool_v3_and_newer_fee_layout() {
    let custom = check(
        &logs::algebra_custom_pool(),
        CustomPool::match_and_decode_strict,
        &[1, 2, 3],
        &[0],
    );
    assert_eq!(
        custom.deployer,
        hex!("1c798614ef4c6a8f8a1aab25785714933e59e963")
    );
    assert_eq!(custom.token0, WETH);
    assert_eq!(custom.token1, USDT);
    let old = logs::algebra_v3_swap();
    assert_eq!(custom.pool, old.address);
    assert!(AlgebraSwap::match_and_decode_strict(&old).is_none());
    let swap = check(&old, V3Swap::match_and_decode_strict, &[1, 2], &[2, 3, 4]);
    assert_eq!(swap.amount0, 62_328_097_447_739_460i64);
    assert_eq!(swap.amount1, -94_489_024);

    let created = check(
        &logs::algebra_pool(),
        Pool::match_and_decode_strict,
        &[1, 2],
        &[0],
    );
    assert_eq!(created.token0, WETH);
    assert_eq!(created.token1, USDT);
    let new = logs::algebra_swap();
    assert_eq!(created.pool, new.address);
    assert!(V3Swap::match_and_decode_strict(&new).is_none());
    let swap = check(
        &new,
        AlgebraSwap::match_and_decode_strict,
        &[1, 2],
        &[2, 3, 4, 5, 6],
    );
    assert_eq!(swap.amount0, -3_635_988_037_760_084i64);
    assert_eq!(swap.amount1, 5_577_390);
    assert_eq!(swap.tick, -202_853);
    assert_eq!(swap.override_fee, 139);
    assert_eq!(swap.plugin_fee, 0);
}

#[test]
fn metric_preserves_packed_swap_words_and_ignores_bin_logs() {
    let factory = logs::metric_created();
    let created = check(
        &factory,
        MetricCreated::match_and_decode_strict,
        &[1, 2, 3],
        &[1, 2, 3, 15, 16, 17, 18, 19, 20, 24, 25],
    );
    let log = logs::metric_swap();
    assert_eq!(created.pool_address, log.address);
    assert_eq!(created.factory, factory.address);
    assert_eq!(created.token0, USDC);
    assert_eq!(created.token1, USDT);
    assert_eq!(created.pool_idx, 89);
    assert_eq!(created.extensions.len(), 2);
    assert_eq!(created.extension_orders.4, 2);
    assert_eq!(created.extension_orders.5, 1);
    assert_eq!(created.non_negative_bin_data_array.len(), 4);
    assert_eq!(created.negative_bin_data_array.len(), 4);
    assert!(MetricSwap::match_and_decode_strict(&logs::metric_bin()).is_none());
    let swap = check(&log, MetricSwap::match_and_decode_strict, &[1, 2], &[]);
    assert_eq!(
        swap.sender,
        hex!("99ab7c1c5eab47801f7937075998527a550fba8a")
    );
    assert_eq!(
        swap.recipient,
        hex!("b4ef300b1139d1dc313b29d2f19970b10a63bfc8")
    );
    assert_eq!(
        swap.details.to_string(),
        "1329375922146979189943185642668540600"
    );
    assert_eq!(
        swap.amount_deltas.to_string(),
        "115792089237316195423570984969209984360113427451195546838017255420757253328903"
    );
    assert_eq!(
        swap.platform_fees.to_string(),
        "71186800617279936666773060228870605467871882062250115072"
    );
}

#[test]
fn balancer_v1_has_no_creation_data_and_three_swap_topics_after_signature() {
    let created = check(
        &logs::balancer_v1_created(),
        LogNewPool::match_and_decode_strict,
        &[1, 2],
        &[],
    );
    let log = logs::balancer_v1();
    assert_eq!(created.pool, log.address);
    assert_eq!(
        created.caller,
        hex!("41a08648c3766f9f9d85598ff102a08f4ef84f84")
    );
    let swap = check(&log, LogSwap::match_and_decode_strict, &[1, 2, 3], &[]);
    assert_eq!(swap.token_in, WETH);
    assert_eq!(swap.token_out, AAVE);
    assert_eq!(swap.token_amount_in, 149_238_885_626_003_744u64);
    assert_eq!(swap.token_amount_out, 2_339_698_969_189_818_550u64);
}

#[test]
fn balancer_v2_vault_links_registration_tokens_and_swap_by_full_pool_id() {
    let created = check(
        &logs::balancer_v2_created(),
        PoolRegistered::match_and_decode_strict,
        &[2],
        &[0],
    );
    let tokens = check(
        &logs::balancer_v2_tokens(),
        TokensRegistered::match_and_decode_strict,
        &[],
        &[3, 4, 6, 7],
    );
    let swap = check(
        &logs::balancer_v2(),
        VaultSwap::match_and_decode_strict,
        &[2, 3],
        &[],
    );
    assert_eq!(
        created.pool_id,
        hex!("3de27efa2f1aa663ae5d458857e731c129069f29000200000000000000000588")
    );
    assert_eq!(created.pool_address, created.pool_id[..20]);
    assert_eq!(created.specialization, 2);
    assert_eq!(tokens.pool_id, created.pool_id);
    assert_eq!(tokens.asset_managers, vec![vec![0; 20]; 2]);
    assert_eq!(swap.pool_id, created.pool_id);
    assert_eq!(
        swap.token_in,
        hex!("7f39c581f595b53c5cb19bd0b3f8da6c935e2ca0")
    );
    assert_eq!(swap.token_out, AAVE);
    assert_eq!(tokens.tokens, [swap.token_in, swap.token_out]);
    assert_eq!(swap.amount_in, 159_806_112_196_314_519u64);
    assert_eq!(swap.amount_out, 3_125_430_940_588_962_164u64);
}

#[test]
fn dodo_v2_all_three_factories_share_the_same_nonindexed_pool_swap() {
    let dpp = check(
        &logs::dodo_dpp(),
        NewDpp::match_and_decode_strict,
        &[],
        &[0, 1, 2, 3],
    );
    let dsp = check(
        &logs::dodo_dsp(),
        NewDsp::match_and_decode_strict,
        &[],
        &[0, 1, 2, 3],
    );
    let dvm = check(
        &logs::dodo_dvm(),
        NewDvm::match_and_decode_strict,
        &[],
        &[0, 1, 2, 3],
    );
    assert_eq!(dpp.base_token, USDT);
    assert_eq!(dsp.quote_token, USDT);
    assert_eq!(dvm.base_token, WETH);
    // DVM swaps quote to base in this transaction.
    for (pool, input, output, log, amount_in, amount_out) in [
        (
            dpp.dpp,
            dpp.base_token,
            dpp.quote_token,
            logs::dpp_swap(),
            "15254681",
            "840943914004491695",
        ),
        (
            dsp.dsp,
            dsp.base_token,
            dsp.quote_token,
            logs::dodo_pool(),
            "47298134000000000000",
            "47330851",
        ),
        (
            dvm.dvm,
            dvm.quote_token,
            dvm.base_token,
            logs::dvm_swap(),
            "310200000000000000000",
            "762808714232620602",
        ),
    ] {
        assert_eq!(pool, log.address);
        let swap = check(&log, DodoSwap::match_and_decode_strict, &[], &[0, 1, 4, 5]);
        assert_eq!(swap.from_token, input);
        assert_eq!(swap.to_token, output);
        assert_eq!(swap.from_amount.to_string(), amount_in);
        assert_eq!(swap.to_amount.to_string(), amount_out);
    }
}

#[test]
fn fluid_deployment_and_nonindexed_swap() {
    let created = check(
        &logs::fluid_created(),
        DexT1Deployed::match_and_decode_strict,
        &[1, 2, 3],
        &[],
    );
    let mut log = logs::fluid();
    assert_eq!(created.dex, log.address);
    assert_eq!(created.dex_id, 12);
    assert_eq!(created.supply_token, USDC);
    assert_eq!(created.borrow_token, [0xee; 20]);
    let swap = check(&log, FluidSwap::match_and_decode_strict, &[], &[0, 3]);
    assert!(!swap.swap0to1);
    assert_eq!(swap.amount_in, 706_734_376_608_308_224u64);
    assert_eq!(swap.amount_out, 1_070_063_214);
    assert_eq!(swap.to, hex!("51c72848c68a965f66fa7a88855f9f7784502a7f"));
    log.data[31] = 2;
    assert!(FluidSwap::match_and_decode_strict(&log).is_none());
}

#[test]
fn maverick_keeps_the_request_tuple_separate_from_executed_amounts() {
    let created = check(
        &logs::maverick_created(),
        MaverickCreated::match_and_decode_strict,
        &[],
        &[0, 1, 6, 7, 8, 9, 10],
    );
    let log = logs::maverick_pool();
    assert_eq!(created.pool_address, log.address);
    assert_eq!(created.token_a, USDC);
    assert_eq!(
        created.token_b,
        hex!("dc035d45d973e3ec169d2276ddab16f1e407384f")
    );
    assert_eq!(created.kinds, 15);
    let swap = check(
        &log,
        PoolSwap::match_and_decode_strict,
        &[],
        &[0, 1, 3, 4, 5],
    );
    assert_eq!(swap.params.0, 152_594_150);
    assert!(swap.params.1);
    assert!(!swap.params.2);
    assert_eq!(swap.params.3, i32::MAX);
    assert_eq!(swap.amount_in, 152_594_150);
    assert_eq!(swap.amount_out.to_string(), "152595650788327734469");
    for field in [3, 4] {
        let mut invalid = log.clone();
        invalid.data[32 * field + 31] = 2;
        assert!(PoolSwap::match_and_decode_strict(&invalid).is_none());
    }
    let mut invalid = log;
    invalid.data[32 * 5 + 28] = 0x80; // sign bit changed, no sign extension
    assert!(PoolSwap::match_and_decode_strict(&invalid).is_none());
}

#[test]
fn curve_extended_exchange_indexes_into_each_deployments_ordered_coins() {
    let tri = check(
        &logs::curve_created(),
        TricryptoPoolDeployed::match_and_decode_strict,
        &[],
        &[0, 3, 4, 5, 6, 7, 14],
    );
    let log = logs::curve_extended();
    assert_eq!(tri.name, "TriCRV");
    assert_eq!(tri.symbol, "crvUSDETHCRV");
    assert_eq!(tri.pool, log.address);
    assert_eq!(
        tri.coins[0],
        hex!("f939e0a03fb07f59a73314e73794be0e57ac1b4e")
    );
    assert_eq!(tri.coins[1], WETH);
    assert_eq!(
        tri.coins[2],
        hex!("d533a949740bb3306d119cc777fa900ba034cd52")
    );
    let exchange = check(&log, TokenExchange::match_and_decode_strict, &[1], &[]);
    assert_eq!(exchange.sold_id, 1);
    assert_eq!(exchange.bought_id, 0);
    assert_eq!(exchange.tokens_sold, 87_306_078_994_492_704u64);
    assert_eq!(exchange.tokens_bought.to_string(), "132607862925838531286");
    assert_eq!(exchange.fee, 53_477_484_384_518_162u64);
    assert_eq!(
        exchange.packed_price_scale.to_string(),
        "44969010872717753610346064354934733977561429018472077310"
    );

    let two = check(
        &logs::twocrypto_created(),
        TwocryptoPoolDeployed::match_and_decode_strict,
        &[],
        &[0, 3, 4, 5, 13],
    );
    let log = logs::twocrypto_swap();
    assert_eq!(two.pool, log.address);
    assert_eq!(two.name, "fynd-pilot wethusdc");
    assert_eq!(two.coins, [USDC, WETH]);
    let exchange = check(&log, TokenExchange::match_and_decode_strict, &[1], &[]);
    assert_eq!(exchange.sold_id, 1);
    assert_eq!(exchange.bought_id, 0);
    assert_eq!(exchange.tokens_sold, 56_298_648_527_287_445u64);
    assert_eq!(exchange.tokens_bought, 85_385_025);
    assert_eq!(exchange.fee, 1_769);
    assert_eq!(
        exchange.packed_price_scale.to_string(),
        "1468548849382183489716"
    );
}

#[test]
fn strict_arrays_reject_aliases_gaps_overflow_and_trailing_data() {
    let mut bad = logs::balancer_v2_tokens();
    bad.data[63] = 64; // Second offset aliases the first array.
    assert!(TokensRegistered::match_and_decode_strict(&bad).is_none());
    bad.data[63] = 192; // Gap after first array.
    assert!(TokensRegistered::match_and_decode_strict(&bad).is_none());
    let mut bad = logs::metric_created();
    bad.data[23 * 32..24 * 32].fill(0xff);
    assert!(MetricCreated::match_and_decode_strict(&bad).is_none());
    let mut bad = logs::metric_created();
    bad.data[24 * 32 - 4..24 * 32].fill(0xff); // u32::MAX elements
    assert!(MetricCreated::match_and_decode_strict(&bad).is_none());
    let mut bad = logs::metric_created();
    bad.data.extend([0; 32]);
    assert!(MetricCreated::match_and_decode_strict(&bad).is_none());
}

#[test]
fn strict_strings_require_utf8_zero_padding_and_canonical_offsets() {
    for (index, value) in [(16 * 32, 0xff), (16 * 32 + 6, 1), (63, 0), (64, 1)] {
        let mut bad = logs::curve_created();
        bad.data[index] = value;
        assert!(TricryptoPoolDeployed::match_and_decode_strict(&bad).is_none());
    }
}

#[test]
fn propamm_preserves_the_actual_output_and_indexed_token_order() {
    use substreams_abis::dex::propamm::ipropamm::events::Swapped;
    use substreams_ethereum::pb::eth::v2::Log;
    // Ethereum block 26653511 after transfers 2544 and 2545.
    // https://etherscan.io/tx/0xca85f2f84457b08c2df7945a8407405d28ea9d067412095c8e2a3cbe8f16492d#eventlog
    let log = Log {
        address: hex!("4367985a63063fc970b009c6e599e9225181f551").to_vec(),
        block_index: 2546,
        topics: vec![
            hex!("1eeaa4acf3c225a4033105c2647625dbb298dec93b14e16253c4231e26c02b1d").to_vec(),
            hex!("000000000000000000000000a245f2b9165a2f90cfba0ee52f80eb0a3f2a4328").to_vec(),
            hex!("000000000000000000000000c02aaa39b223fe8d0a0e5c4f27ead9083c756cc2").to_vec(),
            hex!("000000000000000000000000a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48").to_vec(),
        ],
        data: hex!("0000000000000000000000000000000000000000000000000bce7094041909000000000000000000000000000000000000000000000000000000000048d91a2b00000000000000000000000000000003f1ec2379e79f58e12ec6c4f51ee92149").to_vec(),
        ..Default::default()
    };
    let trade = check(&log, Swapped::match_and_decode_strict, &[1, 2, 3], &[2]);
    assert_eq!(
        trade.sender,
        hex!("a245f2b9165a2f90cfba0ee52f80eb0a3f2a4328")
    );
    assert_eq!(
        trade.token_in,
        hex!("c02aaa39b223fe8d0a0e5c4f27ead9083c756cc2")
    );
    assert_eq!(
        trade.token_out,
        hex!("a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48")
    );
    assert_eq!(
        trade.recipient,
        hex!("00000003f1ec2379e79f58e12ec6c4f51ee92149")
    );
    assert_eq!(trade.amount_in.to_string(), "850741160645822720");
    assert_eq!(trade.amount_out.to_string(), "1222187563");
}
