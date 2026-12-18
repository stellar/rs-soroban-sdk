use soroban_sdk::{contract, contractimpl, contracttype, Env, Error};

// An Option's None is Void and its Some is the inner value, so an inner value
// that can itself be Void cannot be told apart from None.
#[contracttype]
pub struct HoldsOptionOption {
    pub val: Option<Option<u32>>,
}

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    pub fn option_unit(_env: Env, _a: Option<()>) {}

    pub fn option_option(_env: Env, _a: HoldsOptionOption) {}

    // A Result's Err is an Error, so an Ok value that can itself be an Error
    // cannot be told apart from Err.
    pub fn result_result(_env: Env) -> Result<Result<u32, Error>, Error> {
        Ok(Ok(0))
    }

    pub fn result_error(_env: Env) -> Result<Error, Error> {
        Err(Error::from_contract_error(1))
    }
}

fn main() {}
