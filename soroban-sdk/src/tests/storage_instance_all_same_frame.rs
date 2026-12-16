use crate::{self as soroban_sdk, testutils::storage::Instance as _};
use soroban_sdk::{contract, symbol_short, Env};

#[contract]
pub struct Contract;

#[test]
fn test_instance_all_excludes_writes_in_current_frame() {
    let e = Env::default();
    let id = e.register(Contract, ());
    let k = symbol_short!("k");

    // This test captures existing behaviour. Ideally instance `all()` would
    // include writes made in the current frame, the same as persistent and
    // temporary `all()` do.

    e.as_contract(&id, || {
        e.storage().instance().set(&k, &2);
        // Instance writes are held on the current frame until it ends.
        assert!(!e.storage().instance().all().contains_key(k.to_val()));
    });

    e.as_contract(&id, || {
        assert!(e.storage().instance().all().contains_key(k.to_val()));
    });
}
