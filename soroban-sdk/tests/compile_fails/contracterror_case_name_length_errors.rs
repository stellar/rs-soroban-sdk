use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone)]
pub enum Error {
    // 60 bytes, the limit.
    AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA = 1,
    // 61 bytes, over the limit.
    BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB = 2,
}

fn main() {}
