use soroban_sdk::contracttype;

#[contracttype]
#[derive(Copy, Clone)]
pub enum Enum {
    // 60 bytes, the limit.
    AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA = 1,
    // 61 bytes, over the limit.
    BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB = 2,
}

fn main() {}
