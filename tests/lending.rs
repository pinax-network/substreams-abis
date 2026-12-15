use substreams::{hex, scalar::BigInt};
use substreams_abis::lending::{
    aave::governance::aavetokenv3 as aave,
    compound::v2::{cerc20, cether},
};
use substreams_ethereum::{
    pb::eth::v2::{Call, Log},
    Event, Function,
};

#[test]
fn aave_transfer_from_matches_the_proxy_event() {
    // Ethereum 26,617,605, tx 263, AaveTokenV3 delegate call and proxy log.
    // https://etherscan.io/tx/0x40400b5c72a35049f509690a9dc6ff47be65997c1db382a34f93808e0f79253a
    let call = Call {
        address: hex!("5d4aa78b08bc7c530e21bf7447988b1be7991322").to_vec(),
        input: hex!(
            "23b872dd"
            "00000000000000000000000025f2226b597e8f9514b3f68f00f494cf4f286491"
            "0000000000000000000000008cd6437feaeb1a3a0cd65a16de2ad26bff1f5e43"
            "0000000000000000000000000000000000000000000000000891e26b35805710"
        )
        .to_vec(),
        return_data: hex!("0000000000000000000000000000000000000000000000000000000000000001")
            .to_vec(),
        ..Default::default()
    };
    let log = Log {
        address: hex!("7fc66500c84a76ad7e9c93437bfc5ac33e2ddae9").to_vec(),
        topics: vec![
            hex!("ddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef").to_vec(),
            hex!("00000000000000000000000025f2226b597e8f9514b3f68f00f494cf4f286491").to_vec(),
            hex!("0000000000000000000000008cd6437feaeb1a3a0cd65a16de2ad26bff1f5e43").to_vec(),
        ],
        data: hex!("0000000000000000000000000000000000000000000000000891e26b35805710").to_vec(),
        ..Default::default()
    };
    let transfer = aave::functions::TransferFrom::match_and_decode(&call).unwrap();
    assert!(aave::functions::TransferFrom::output_call(&call).unwrap());
    let event = aave::events::Transfer::match_and_decode(&log).unwrap();
    assert_eq!(event.from, transfer.from);
    assert_eq!(event.to, transfer.to);
    assert_eq!(event.value, transfer.amount);
    assert_eq!(event.value, BigInt::from(617_523_574_013_450_000u64));
}

#[test]
fn aave_governance_delegation_has_its_own_selector_and_event() {
    // Synthetic delegateByType(address,uint8) and DelegateChanged(address,address,uint8).
    let call = Call {
        input: hex!(
            "dc937e1c"
            "0000000000000000000000002222222222222222222222222222222222222222"
            "0000000000000000000000000000000000000000000000000000000000000001"
        )
        .to_vec(),
        ..Default::default()
    };
    let mut log = Log {
        topics: vec![
            hex!("e8d51c8e11bd570db1734c8ec775785330e77007feed45c43b608ef33ff914bd").to_vec(),
            hex!("0000000000000000000000001111111111111111111111111111111111111111").to_vec(),
            hex!("0000000000000000000000002222222222222222222222222222222222222222").to_vec(),
        ],
        data: hex!("0000000000000000000000000000000000000000000000000000000000000001").to_vec(),
        ..Default::default()
    };
    let request = aave::functions::DelegateByType::match_and_decode(&call).unwrap();
    let event = aave::events::DelegateChanged::match_and_decode(&log).unwrap();
    assert_eq!(event.delegator, [0x11; 20]);
    assert_eq!(event.delegatee, request.delegatee);
    assert_eq!(event.delegation_type, BigInt::from(1));
    assert_eq!(event.delegation_type, request.delegation_type);
    assert!(!aave::events::Transfer::match_log(&log));
    log.topics.pop();
    assert!(!aave::events::DelegateChanged::match_log(&log));
}

#[test]
fn compound_v2_initial_exchange_rates_use_different_underlying_scales() {
    // Original Ethereum cUSDC and cETH constructor arguments, from the verified
    // contract metadata linked in abi/lending/compound/README.md.
    let usdc = cerc20::constructor::Constructor::decode(&hex!(
        "000000000000000000000000a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48"
        "0000000000000000000000003d9819210a31b4961b30ef54be2aed79b9c9cd3b"
        "000000000000000000000000c64c4cba055efa614ce01f4bad8a9f519c4f8fab"
        "0000000000000000000000000000000000000000000000000000b5e620f48000"
        "00000000000000000000000000000000000000000000000000000000000000e0"
        "0000000000000000000000000000000000000000000000000000000000000120"
        "0000000000000000000000000000000000000000000000000000000000000008"
        "0000000000000000000000000000000000000000000000000000000000000011"
        "436f6d706f756e642055534420436f696e000000000000000000000000000000"
        "0000000000000000000000000000000000000000000000000000000000000005"
        "6355534443000000000000000000000000000000000000000000000000000000"
    ))
    .unwrap();
    let eth = cether::constructor::Constructor::decode(&hex!(
        "0000000000000000000000003d9819210a31b4961b30ef54be2aed79b9c9cd3b"
        "000000000000000000000000c64c4cba055efa614ce01f4bad8a9f519c4f8fab"
        "000000000000000000000000000000000000000000a56fa5b99019a5c8000000"
        "00000000000000000000000000000000000000000000000000000000000000c0"
        "0000000000000000000000000000000000000000000000000000000000000100"
        "0000000000000000000000000000000000000000000000000000000000000008"
        "000000000000000000000000000000000000000000000000000000000000000e"
        "436f6d706f756e64204574686572000000000000000000000000000000000000"
        "0000000000000000000000000000000000000000000000000000000000000004"
        "6345544800000000000000000000000000000000000000000000000000000000"
    ))
    .unwrap();
    assert_eq!(
        usdc.underlying,
        hex!("a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48")
    );
    assert_eq!(usdc.symbol, "cUSDC");
    assert_eq!(eth.symbol, "cETH");
    assert_eq!(usdc.decimals, BigInt::from(8));
    assert_eq!(eth.decimals, usdc.decimals);
    assert_eq!(
        usdc.initial_exchange_rate_mantissa.to_string(),
        "200000000000000"
    );
    assert_eq!(
        eth.initial_exchange_rate_mantissa.to_string(),
        "200000000000000000000000000"
    );
}

#[test]
fn compound_v2_distinguishes_erc20_and_payable_mint_calls() {
    let usdc = Call {
        input: hex!("a0712d6800000000000000000000000000000000000000000000000000000000000f4240")
            .to_vec(),
        ..Default::default()
    };
    let eth = Call {
        input: hex!("1249c58b").to_vec(),
        ..Default::default()
    };
    let mint = cerc20::functions::Mint::match_and_decode(&usdc).unwrap();
    assert_eq!(mint.mint_amount, BigInt::from(1_000_000));
    assert!(cether::functions::Mint::match_and_decode(&eth).is_some());
    assert!(!cether::functions::Mint::match_call(&usdc));
    assert!(!cerc20::functions::Mint::match_call(&eth));
}

#[test]
fn compound_v2_snapshot_keeps_shares_borrows_and_rate_separate() {
    let mut call = Call {
        input: hex!("c37f68e20000000000000000000000001111111111111111111111111111111111111111")
            .to_vec(),
        return_data: hex!(
            "0000000000000000000000000000000000000000000000000000000000000000"
            "000000000000000000000000000000000000000000000000000000000000000a"
            "0000000000000000000000000000000000000000000000000000000000000014"
            "0000000000000000000000000000000000000000000000000000b5e620f48000"
        )
        .to_vec(),
        ..Default::default()
    };
    let query = cerc20::functions::GetAccountSnapshot::match_and_decode(&call).unwrap();
    assert_eq!(query.account, [0x11; 20]);
    let (error, shares, borrowed, rate) =
        cerc20::functions::GetAccountSnapshot::output_call(&call).unwrap();
    assert_eq!(error, BigInt::from(0));
    assert_eq!(shares, BigInt::from(10));
    assert_eq!(borrowed, BigInt::from(20));
    assert_eq!(rate, BigInt::from(200_000_000_000_000u64));
    call.return_data.pop();
    assert!(cerc20::functions::GetAccountSnapshot::output_call(&call).is_err());
}

#[test]
fn compound_v2_legacy_accrual_has_three_fields() {
    // The 2019 contracts emit AccrueInterest(uint256,uint256,uint256).
    // A later revision prepends cashPrior, which changes the topic and size.
    let mut log = Log {
        topics: vec![
            hex!("875352fb3fadeb8c0be7cbbe8ff761b308fa7033470cd0287f02f3436fd76cb9").to_vec(),
        ],
        data: hex!(
            "0000000000000000000000000000000000000000000000000000000000000001"
            "0000000000000000000000000000000000000000000000000000000000000002"
            "0000000000000000000000000000000000000000000000000000000000000003"
        )
        .to_vec(),
        ..Default::default()
    };
    let usdc = cerc20::events::AccrueInterest::match_and_decode(&log).unwrap();
    let eth = cether::events::AccrueInterest::match_and_decode(&log).unwrap();
    assert_eq!(usdc.interest_accumulated, BigInt::from(1));
    assert_eq!(usdc.borrow_index, BigInt::from(2));
    assert_eq!(usdc.total_borrows, BigInt::from(3));
    assert_eq!(eth.borrow_index, usdc.borrow_index);
    log.topics[0] =
        hex!("4dec04e750ca11537cabcd8a9eab06494de08da3735bc8871cd41250e190bc04").to_vec();
    assert!(!cerc20::events::AccrueInterest::match_log(&log));
    log.data.extend([0; 32]);
    assert!(!cether::events::AccrueInterest::match_log(&log));
}
