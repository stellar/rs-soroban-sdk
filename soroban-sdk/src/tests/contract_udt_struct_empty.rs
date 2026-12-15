//! Contract types with no fields publish the same spec whether they are a
//! named struct or a tuple struct, but a named struct encodes as a map and a
//! tuple struct encodes as a vec. So the spec does not say which encoding a
//! contract expects, and a client generated from the spec gets it wrong.
use crate as soroban_sdk;
use soroban_sdk::{symbol_short, vec, Env, IntoVal, Map, Symbol, Val, Vec};
use stellar_xdr::{ScSpecEntry, ScSpecUdtStructV0};

const WASM: &[u8] = include_bytes!("../../../target/wasm32v1-none/release/test_empty_struct.wasm");

mod imported {
    use crate as soroban_sdk;
    soroban_sdk::contractimport!(file = "../target/wasm32v1-none/release/test_empty_struct.wasm");
}

#[test]
fn test_spec_is_identical() {
    let entries = soroban_spec::read::from_wasm(WASM).unwrap();
    let structs: std::vec::Vec<&ScSpecUdtStructV0> = entries
        .iter()
        .filter_map(|e| match e {
            ScSpecEntry::UdtStructV0(s) => Some(s),
            _ => None,
        })
        .collect();
    let named = structs
        .iter()
        .find(|s| s.name.to_utf8_string_lossy() == "::test_empty_struct::EmptyNamed")
        .unwrap();
    let tuple = structs
        .iter()
        .find(|s| s.name.to_utf8_string_lossy() == "::test_empty_struct::EmptyTuple")
        .unwrap();
    assert!(named.fields.is_empty());
    assert!(tuple.fields.is_empty());
    assert_eq!(named.doc, tuple.doc);
    assert_eq!(named.lib, tuple.lib);
}

#[test]
fn test_encoding_differs() {
    let env = Env::default();
    let id = env.register(WASM, ());

    let empty_map: Val = Map::<Symbol, Val>::new(&env).into_val(&env);
    let empty_vec: Val = Vec::<Val>::new(&env).into_val(&env);

    // The named struct only accepts a map.
    let r = env.try_invoke_contract::<Val, soroban_sdk::Error>(
        &id,
        &symbol_short!("named"),
        vec![&env, empty_map],
    );
    assert!(r.is_ok());
    let r = env.try_invoke_contract::<Val, soroban_sdk::Error>(
        &id,
        &symbol_short!("named"),
        vec![&env, empty_vec],
    );
    assert!(r.is_err());

    // The tuple struct only accepts a vec.
    let r = env.try_invoke_contract::<Val, soroban_sdk::Error>(
        &id,
        &symbol_short!("tuple"),
        vec![&env, empty_vec],
    );
    assert!(r.is_ok());
    let r = env.try_invoke_contract::<Val, soroban_sdk::Error>(
        &id,
        &symbol_short!("tuple"),
        vec![&env, empty_map],
    );
    assert!(r.is_err());
}

#[test]
fn test_imported_client_sends_vec_for_named() {
    let env = Env::default();
    let id = env.register(WASM, ());
    let client = imported::Client::new(&env, &id);

    // The imported tuple struct works.
    assert!(client.try_tuple(&imported::EmptyTuple()).is_ok());

    // The imported named struct is generated as a tuple struct, so it is sent
    // as a vec, and the contract rejects it.
    assert!(client.try_named(&imported::EmptyNamed()).is_err());
}
