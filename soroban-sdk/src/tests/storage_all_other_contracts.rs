use crate::{
    self as soroban_sdk,
    testutils::storage::{Instance as _, Persistent as _, Temporary as _},
    Map, Val,
};
use soroban_sdk::{contract, Env};

#[contract]
pub struct Contract;

#[test]
fn test_all_excludes_other_contracts_entries() {
    let e = Env::default();
    let a = e.register(Contract, ());
    let b = e.register(Contract, ());

    e.as_contract(&a, || {
        e.storage().instance().set(&1, &1);
        e.storage().persistent().set(&2, &2);
        e.storage().temporary().set(&3, &3);
    });
    e.as_contract(&b, || {
        e.storage().instance().set(&4, &4);
        e.storage().persistent().set(&5, &5);
        e.storage().temporary().set(&6, &6);
    });

    e.as_contract(&a, || {
        assert_eq!(
            e.storage().instance().all(),
            Map::<Val, Val>::from_array(&e, [(1.into(), 1.into())])
        );
        assert_eq!(
            e.storage().persistent().all(),
            Map::<Val, Val>::from_array(&e, [(2.into(), 2.into())])
        );
        assert_eq!(
            e.storage().temporary().all(),
            Map::<Val, Val>::from_array(&e, [(3.into(), 3.into())])
        );
    });
    e.as_contract(&b, || {
        assert_eq!(
            e.storage().instance().all(),
            Map::<Val, Val>::from_array(&e, [(4.into(), 4.into())])
        );
        assert_eq!(
            e.storage().persistent().all(),
            Map::<Val, Val>::from_array(&e, [(5.into(), 5.into())])
        );
        assert_eq!(
            e.storage().temporary().all(),
            Map::<Val, Val>::from_array(&e, [(6.into(), 6.into())])
        );
    });
}

#[test]
#[should_panic(expected = "`env.as_contract()`")]
fn test_instance_all_outside_contract_panics() {
    let e = Env::default();
    let _ = e.storage().instance().all();
}

#[test]
#[should_panic(expected = "`env.as_contract()`")]
fn test_persistent_all_outside_contract_panics() {
    let e = Env::default();
    let _ = e.storage().persistent().all();
}

#[test]
#[should_panic(expected = "`env.as_contract()`")]
fn test_temporary_all_outside_contract_panics() {
    let e = Env::default();
    let _ = e.storage().temporary().all();
}
