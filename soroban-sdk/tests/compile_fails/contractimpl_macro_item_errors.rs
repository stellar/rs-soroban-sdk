// Macro invocations in `#[contractimpl]` impl blocks and `#[contracttrait]`
// traits are rejected.

use soroban_sdk::{contract, contractimpl, contracttrait};

macro_rules! generate_fn {
    ($vis:vis $name:ident) => {
        $vis fn $name() -> u32 {
            1
        }
    };
}

#[contracttrait]
pub trait Trait {
    generate_fn!(from_trait_macro);
}

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    generate_fn!(pub from_impl_macro);
}

#[contractimpl(contracttrait)]
impl Trait for Contract {}

fn main() {}
