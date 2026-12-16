// Contract types with no fields are rejected, because an empty named struct
// and an empty tuple struct publish the same spec but encode differently. Unit
// structs, which also have no fields, are rejected too.
use soroban_sdk::contracttype;

#[contracttype]
pub struct EmptyNamed {}

#[contracttype]
pub struct EmptyTuple();

#[contracttype]
pub struct EmptyUnit;

fn main() {}
