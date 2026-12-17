//! Built-in attributes written as raw identifiers (e.g. `#[r#cfg]`, `#[r#doc]`)
//! are the same attributes to rustc, so the macros must treat them the same as
//! their plain spellings.

mod cfg_on_trait_fn {
    use crate as soroban_sdk;
    use soroban_sdk::{contract, contractimpl, contracttrait, Address, Env};

    #[contracttrait]
    pub trait RawCfgFnTrait {
        #[r#cfg(any())]
        fn gone(env: Env) -> u32;

        fn here(env: Env) -> u32 {
            let _ = env;
            7
        }
    }

    // These would collide with the generated items, and fail to compile, if the
    // macros generated `gone` without the `#[r#cfg(any())]` that removes it.
    #[allow(dead_code)]
    impl RawCfgFnTraitClient<'_> {
        pub fn gone(&self) {}
    }
    #[allow(dead_code)]
    impl RawCfgFnTraitArgs {
        pub fn gone() {}
    }
    #[allow(dead_code)]
    impl RawCfgFnTraitSpec {
        pub fn spec_xdr_gone() {}
    }

    #[contract]
    pub struct Contract;

    #[contractimpl(contracttrait)]
    impl RawCfgFnTrait for Contract {}

    #[test]
    fn test_kept_fn_callable() {
        let env = Env::default();
        let contract_id: Address = env.register(Contract, ());
        let client = RawCfgFnTraitClient::new(&env, &contract_id);
        assert_eq!(client.here(), 7);
    }
}

mod cfg_on_contractimpl_fn {
    use crate as soroban_sdk;
    use soroban_sdk::{contract, contractimpl, Env};

    #[contract]
    pub struct Contract;

    #[contractimpl]
    impl Contract {
        #[r#cfg(any())]
        pub fn gone() -> u32 {
            1
        }

        pub fn here() -> u32 {
            2
        }
    }

    // Would collide with the generated client fn if `gone` was not removed.
    #[allow(dead_code)]
    impl ContractClient<'_> {
        pub fn gone(&self) {}
    }

    #[test]
    fn test_kept_fn_callable() {
        let env = Env::default();
        let contract_id = env.register(Contract, ());
        let client = ContractClient::new(&env, &contract_id);
        assert_eq!(client.here(), 2);
    }
}

mod cfg_on_trait_override {
    use crate as soroban_sdk;
    use soroban_sdk::{contract, contractimpl, contracttrait, Env};

    #[contracttrait]
    pub trait RawCfgOverrideTrait {
        fn f(env: Env) -> u32 {
            let _ = env;
            1
        }
    }

    #[contract]
    pub struct Removed;

    #[contractimpl(contracttrait)]
    impl RawCfgOverrideTrait for Removed {
        #[r#cfg(any())]
        fn f(env: Env) -> u32 {
            let _ = env;
            2
        }
    }

    #[contract]
    pub struct Kept;

    #[contractimpl(contracttrait)]
    impl RawCfgOverrideTrait for Kept {
        #[r#cfg(all())]
        fn f(env: Env) -> u32 {
            let _ = env;
            3
        }
    }

    #[test]
    fn test_override_cfg() {
        let env = Env::default();
        let removed = env.register(Removed, ());
        let kept = env.register(Kept, ());
        assert_eq!(RawCfgOverrideTraitClient::new(&env, &removed).f(), 1);
        assert_eq!(RawCfgOverrideTraitClient::new(&env, &kept).f(), 3);
    }
}

mod doc {
    use crate as soroban_sdk;
    use soroban_sdk::{contract, contractimpl, contracttype};
    use stellar_xdr::{Limits, ReadXdr, ScSpecEntry, ScSpecUdtStructV0};

    #[contracttype]
    #[r#doc = "S doc."]
    pub struct S {
        #[r#doc = "a doc."]
        pub a: u32,
    }

    #[contract]
    pub struct Contract;

    #[contractimpl]
    impl Contract {
        #[r#doc = "f doc."]
        pub fn f() {}
    }

    #[test]
    fn test_type_spec() {
        let entry = ScSpecEntry::from_xdr(S::spec_xdr(), Limits::none()).unwrap();
        let ScSpecEntry::UdtStructV0(ScSpecUdtStructV0 { doc, fields, .. }) = entry else {
            panic!("unexpected spec entry: {entry:?}");
        };
        assert_eq!(doc.to_utf8_string().unwrap(), "S doc.");
        assert_eq!(fields[0].doc.to_utf8_string().unwrap(), "a doc.");
    }

    #[test]
    fn test_fn_spec() {
        let entry = ScSpecEntry::from_xdr(Contract::spec_xdr_f(), Limits::none()).unwrap();
        let ScSpecEntry::FunctionV0(f) = entry else {
            panic!("unexpected spec entry: {entry:?}");
        };
        assert_eq!(f.doc.to_utf8_string().unwrap(), "f doc.");
    }
}
