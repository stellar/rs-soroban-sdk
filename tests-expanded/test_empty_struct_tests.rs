#![feature(prelude_import)]
//! Contract types with no fields, as a named struct and as a tuple struct.
//!
//! An empty named struct only compiles as a contract type without testutils,
//! so the contract is only built for wasm.
#![no_std]
#[macro_use]
extern crate core;
#[prelude_import]
use core::prelude::rust_2021::*;
#[rustc_main]
#[coverage(off)]
#[doc(hidden)]
pub fn main() -> () {
    extern crate test;
    test::test_main_static(&[])
}
