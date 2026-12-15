//! Contract types with no fields, as a named struct and as a tuple struct.
//!
//! An empty named struct only compiles as a contract type without testutils,
//! so the contract is only built for wasm.
#![no_std]
#![cfg(target_family = "wasm")]
use soroban_sdk::{contract, contractimpl, contracttype};

#[contracttype]
pub struct EmptyNamed {}

#[contracttype]
pub struct EmptyTuple();

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    pub fn named(v: EmptyNamed) -> EmptyNamed {
        v
    }

    pub fn tuple(v: EmptyTuple) -> EmptyTuple {
        v
    }
}
