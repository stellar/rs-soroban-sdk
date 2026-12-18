//! Types that nest Option and Result without being ambiguous are accepted in a
//! contract's interface, alongside the ambiguous ones that are rejected.

use crate as soroban_sdk;
use soroban_sdk::{
    contract, contractimpl, contracttype, map, vec, Env, Error, IntoVal, Map, TryIntoVal, Val, Vec,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Choice {
    A(Option<u32>),
    B(Vec<Option<u32>>),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inner {
    pub val: Option<u32>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Outer {
    pub inner: Inner,
    pub inners: Vec<Inner>,
}

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    pub fn map_unit(v: Map<u32, ()>) -> Map<u32, ()> {
        v
    }

    pub fn vec_unit(v: Vec<()>) -> Vec<()> {
        v
    }

    pub fn option_vec_option(v: Option<Vec<Option<u32>>>) -> Option<Vec<Option<u32>>> {
        v
    }

    pub fn option_map_option(
        v: Option<Map<Option<u32>, Option<u32>>>,
    ) -> Option<Map<Option<u32>, Option<u32>>> {
        v
    }

    pub fn tuple_option(v: (u32, Option<u32>)) -> (u32, Option<u32>) {
        v
    }

    pub fn enum_option(v: Choice) -> Choice {
        v
    }

    pub fn struct_option(v: Outer) -> Outer {
        v
    }

    pub fn option_struct_option(v: Option<Inner>) -> Option<Inner> {
        v
    }

    pub fn option_enum_option(v: Option<Choice>) -> Option<Choice> {
        v
    }

    pub fn option_val(v: Option<Val>) -> Option<Val> {
        v
    }

    pub fn result_val(v: Val) -> Result<Val, Error> {
        Ok(v)
    }

    pub fn result_vec_error(env: Env) -> Result<Vec<Error>, Error> {
        Ok(vec![&env, Error::from_contract_error(1)])
    }
}

#[test]
fn test_map_unit() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    let v = map![&env, (1, ())];
    assert_eq!(client.map_unit(&v), v);
}

#[test]
fn test_vec_unit() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    let v = vec![&env, ()];
    assert_eq!(client.vec_unit(&v), v);
}

#[test]
fn test_option_vec_option() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    assert_eq!(client.option_vec_option(&None), None);
    let v = Some(vec![&env, None, Some(2)]);
    assert_eq!(client.option_vec_option(&v), v);
}

#[test]
fn test_option_map_option() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    assert_eq!(client.option_map_option(&None), None);
    let v = Some(map![&env, (None, Some(1)), (Some(2), None)]);
    assert_eq!(client.option_map_option(&v), v);
}

#[test]
fn test_tuple_option() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    assert_eq!(client.tuple_option(&(3, None)), (3, None));
    assert_eq!(client.tuple_option(&(3, Some(4))), (3, Some(4)));
}

#[test]
fn test_enum_option() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    assert_eq!(client.enum_option(&Choice::A(None)), Choice::A(None));
    let v = Choice::B(vec![&env, None, Some(5)]);
    assert_eq!(client.enum_option(&v), v);
}

#[test]
fn test_struct_option() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    let v = Outer {
        inner: Inner { val: None },
        inners: vec![&env, Inner { val: Some(6) }, Inner { val: None }],
    };
    assert_eq!(client.struct_option(&v), v);
}

#[test]
fn test_option_struct_option() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    assert_eq!(client.option_struct_option(&None), None);
    let v = Some(Inner { val: None });
    assert_eq!(client.option_struct_option(&v), v);
    let v = Some(Inner { val: Some(7) });
    assert_eq!(client.option_struct_option(&v), v);
}

#[test]
fn test_option_enum_option() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    assert_eq!(client.option_enum_option(&None), None);
    let v = Some(Choice::A(None));
    assert_eq!(client.option_enum_option(&v), v);
    let v = Some(Choice::A(Some(8)));
    assert_eq!(client.option_enum_option(&v), v);
}

#[test]
fn test_option_val() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    assert!(client.option_val(&None).is_none());
    let v: u32 = client
        .option_val(&Some(6u32.into_val(&env)))
        .unwrap()
        .try_into_val(&env)
        .unwrap();
    assert_eq!(v, 6);
}

#[test]
fn test_result_val() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    let v: u32 = client
        .result_val(&7u32.into_val(&env))
        .try_into_val(&env)
        .unwrap();
    assert_eq!(v, 7);
}

#[test]
fn test_result_vec_error() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    assert_eq!(
        client.result_vec_error(),
        vec![&env, Error::from_contract_error(1)]
    );
}
