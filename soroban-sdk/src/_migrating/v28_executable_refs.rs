//! `Address::executable()` resolves executable references, whose owner can change a contract's code.
//!
//! In protocol 28 a contract can run an executable reference
//! ([`ContractExecutable::ExternalRef`]) instead of a fixed Wasm hash. The reference names an entry
//! owned by a contract (see [`ExecutableRefs`]), and the contract runs whatever Wasm that entry
//! points to. The change comes from [CAP-85](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0085.md).
//!
//! ## Changed Behaviour
//!
//! For a contract that uses an executable reference, [`Address::executable`] returns
//! [`Executable::Wasm`] with the hash the reference currently points to. The result looks the same
//! as for a contract deployed with that Wasm hash directly, and doesn't show that the hash came
//! through a reference.
//!
//! Before protocol 28 only the contract itself could change its code, with
//! [`Deployer::update_current_contract`]. Now a third party, the owner of the reference entry, can
//! change it at any time with [`ExecutableRefs::set`].
//!
//! Unlike most changes in the SDK, this one doesn't depend on the SDK version a contract is built
//! with. Executable references come with protocol 28, so once the network runs protocol 28 every
//! contract can call or be called by contracts that use them, including contracts already deployed
//! and contracts built with an earlier SDK.
//!
//! ## Migrating
//!
//! Contracts that trust a counterparty because its Wasm hash is on an allowlist should check the
//! hash right before each call to it, not check it once and cache the decision. The hash only
//! holds for the call made right after the check, with no other call in between.
//!
//! ```
//! use soroban_sdk::{
//!     contract, contractclient, contractimpl, symbol_short, Address, BytesN, Env, Executable,
//! };
//!
//! #[contractclient(name = "CounterpartyClient")]
//! pub trait Counterparty {
//!     fn exec(env: Env);
//! }
//!
//! #[contract]
//! pub struct Contract;
//!
//! #[contractimpl]
//! impl Contract {
//!     pub fn call(env: Env, counterparty: Address) {
//!         let trusted: BytesN<32> = env.storage().instance().get(&symbol_short!("trusted")).unwrap();
//!         // 👇 👀 Check the hash right before every call, rather than caching that the
//!         // counterparty was trusted. The owner of an executable reference can change the code
//!         // at any time.
//!         assert_eq!(counterparty.executable(), Some(Executable::Wasm(trusted)));
//!         CounterpartyClient::new(&env, &counterparty).exec();
//!     }
//! }
//! # fn main() { }
//! ```
//!
//! [`Address::executable`]: crate::Address::executable
//! [`Executable::Wasm`]: crate::Executable::Wasm
//! [`ContractExecutable::ExternalRef`]: crate::ContractExecutable::ExternalRef
//! [`ExecutableRefs`]: crate::executable_refs::ExecutableRefs
//! [`ExecutableRefs::set`]: crate::executable_refs::ExecutableRefs::set
//! [`Deployer::update_current_contract`]: crate::deploy::Deployer::update_current_contract
