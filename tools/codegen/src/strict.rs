//! Opt in selected events to canonical checks without changing the
//! generated Event implementation. Derive field order and widths from the ABI.

use anyhow::{bail, ensure, Result};
use ethabi::{Contract, ParamType};
use heck::ToUpperCamelCase;
use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub fn append(relative: &Path, contract: &Contract, output: &Path) -> Result<()> {
    let names: &[&str] = match relative.to_string_lossy().replace('\\', "/").as_str() {
        "dex/velodrome/PoolFactory.json"
        | "dex/velodrome/slipstream/CLFactory.json"
        | "dex/pancakeswap/v3/Factory.json" => &["PoolCreated"],
        "dex/erc4626_hook/ERC4626Hook.json" => &["HookSwap"],
        "dex/algebra/Factory.json" => &["CustomPool", "Pool"],
        "dex/balancer/v1/BFactory.json" => &["LOG_NEW_POOL"],
        "dex/balancer/v1/BPool.json" => &["LOG_SWAP"],
        "dex/balancer/v2/Vault.json" => &["PoolRegistered", "TokensRegistered", "Swap"],
        "dex/curvefi/CryptoSwapNG.json" => &["TokenExchange"],
        "dex/curvefi/TricryptoFactory.json" => &["TricryptoPoolDeployed"],
        "dex/curvefi/TwocryptoFactory.json" => &["TwocryptoPoolDeployed"],
        "dex/dodo/v2/DPPFactory.json" => &["NewDPP"],
        "dex/dodo/v2/DSPFactory.json" => &["NewDSP"],
        "dex/dodo/v2/DVMFactory.json" => &["NewDVM"],
        "dex/dodo/v2/Pool.json" => &["DODOSwap"],
        "dex/fluid/Factory.json" => &["DexT1Deployed"],
        "dex/maverick/v2/Factory.json" | "dex/metric/Factory.json" => &["PoolCreated"],
        "dex/maverick/v2/Pool.json" => &["PoolSwap"],
        "dex/propamm/IPropAMM.json" => &["Swapped"],
        "standard/ERC20.json" => &["Transfer"],
        "dex/uniswap/v2/Factory.json" => &["PairCreated"],
        "dex/uniswap/v4/PoolManager.json" => &["Initialize", "Swap"],
        "dex/algebra/Pool.json"
        | "dex/velodrome/Pool.json"
        | "dex/fluid/Dex.json"
        | "dex/metric/Pool.json"
        | "dex/eulerswap/v1/EulerSwap.json"
        | "dex/uniswap/v2/Pair.json"
        | "dex/uniswap/v3/Pool.json"
        | "dex/pancakeswap/v3/Pool.json" => &["Swap"],
        _ => return Ok(()),
    };

    let mut file = OpenOptions::new().append(true).open(output)?;
    for &name in names {
        let [event] = contract.events_by_name(name)?.as_slice() else {
            bail!("overloaded event {name} needs an explicit binding");
        };
        ensure!(!event.anonymous, "anonymous event {name}");
        let mut topics = Vec::new();
        let mut data = Vec::new();
        for input in &event.inputs {
            if input.indexed {
                // Indexed structs, arrays and strings are hashes, not ABI words.
                topics.push(word(&input.kind)?);
                continue;
            }
            match &input.kind {
                // Static tuples and fixed arrays occupy consecutive head words.
                ParamType::Tuple(items) => {
                    for field in items {
                        data.push(word(field)?);
                    }
                }
                ParamType::FixedArray(item, size) => {
                    data.extend(std::iter::repeat_n(word(item)?, *size));
                }
                ParamType::Array(item) => {
                    let element = word(item)?;
                    data.push(quote!(Array(&#element)));
                }
                ParamType::String => data.push(quote!(Text)),
                kind => data.push(word(kind)?),
            }
        }
        // Match the Rust type name emitted by substreams-ethereum-abigen.
        let event_type = format_ident!("{}", name.to_upper_camel_case());
        let code = quote! {
            impl events::#event_type {
                /// Check the signature, word lengths, address padding and integer
                /// widths (including sign extension) before decoding the event.
                pub fn match_and_decode_strict<L: substreams_ethereum::LogLike>(log: &L) -> Option<Self> {
                    use crate::strict::Word::*;
                    crate::strict::decode(log, &[#(#topics),*], &[#(#data),*])
                }
            }
        };
        let parsed = syn::parse2(code)?;
        write!(file, "\n{}", prettyplease::unparse(&parsed))?;
    }
    Ok(())
}

fn word(kind: &ParamType) -> Result<TokenStream> {
    Ok(match kind {
        ParamType::Bool => quote!(Bool),
        ParamType::Address => quote!(Address),
        ParamType::FixedBytes(32) => quote!(Bytes32),
        ParamType::Int(bits) | ParamType::Uint(bits) => {
            ensure!(
                (8..=256).contains(bits) && bits % 8 == 0,
                "invalid integer width {bits}"
            );
            let width = Literal::usize_unsuffixed(*bits);
            if matches!(kind, ParamType::Int(_)) {
                quote!(Int(#width))
            } else {
                quote!(Uint(#width))
            }
        }
        _ => bail!("unsupported strict event type {kind}"),
    })
}
