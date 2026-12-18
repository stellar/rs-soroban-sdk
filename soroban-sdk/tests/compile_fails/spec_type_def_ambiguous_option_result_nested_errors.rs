use soroban_sdk::{contract, contractevent, contractimpl, contracttype, Env, Error, Map, Vec};

// The ambiguous forms are rejected wherever they appear in a contract's
// interface, including inside containers, other contract types, and enums.

#[contracttype]
pub struct InVec {
    pub val: Vec<Option<()>>,
}

#[contracttype]
pub struct InVecOptionOption {
    pub val: Vec<Option<Option<u32>>>,
}

#[contracttype]
pub struct InMapKey {
    pub val: Map<Option<Option<u32>>, u32>,
}

#[contracttype]
pub struct InMapVal {
    pub val: Map<u32, Option<Option<u32>>>,
}

// A type holding one that is rejected is not itself rejected, as the error is
// on the inner type.
#[contracttype]
pub struct Inner {
    pub val: Option<Option<u32>>,
}

#[contracttype]
pub struct Outer {
    pub inner: Inner,
    pub inners: Vec<Inner>,
}

#[contracttype]
pub enum InEnum {
    A(Option<()>),
    B(Option<Option<u32>>),
    C(Vec<Option<Option<u32>>>),
}

#[contractevent]
pub struct InEvent {
    pub val: Vec<Option<()>>,
}

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    pub fn arg_in_vec(_env: Env, _a: Vec<Option<()>>) {}

    pub fn arg_option_result(_env: Env, _a: Option<Result<(), Error>>) {}

    pub fn ret_in_map(_env: Env) -> Map<u32, Result<Error, Error>> {
        unimplemented!()
    }

    pub fn ret_result_option(_env: Env) -> Result<Option<Error>, Error> {
        unimplemented!()
    }

    pub fn ret_in_vec_in_result(_env: Env) -> Result<Vec<Result<Error, Error>>, Error> {
        unimplemented!()
    }
}

fn main() {}
