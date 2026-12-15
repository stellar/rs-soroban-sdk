//! Deploy contains types for deploying contracts.
//!
//! Contracts are assigned a deterministic address that is derived from a set
//! of arguments. A contract may choose which set of arguments to use to
//! deploy with:
//!
//! - [Deployer::with_current_contract] – A contract deployed by the currently
//! executing contract will have an address derived from the currently
//! executing contract's address and a salt.
//!
//! The deployer can be created using [Env::deployer].
//!
//! Deployment consumes an address permanently. In contracts where
//! deployment, and allocation of the address, should only be performable by
//! authorized users, the function should also require auth.
//!
//! ### Examples
//!
//! The examples below show a contract deploying other contracts with
//! [Deployer::with_current_contract]: from a Wasm hash, with constructor
//! arguments, from an executable reference, and deriving the address before
//! deploying.
//!
//! The examples use fixed salts for simplicity. With a fixed salt the first
//! call fixes the code at that address and can only be called once. If the
//! salt is an input, the caller chooses the address. If the salt is dynamic
//! and chosen by the contract, the contract determines the address. If the
//! Wasm hash is an input, the caller also chooses the code deployed.
//!
//! #### Deploy a contract without constructor (or 0-argument constructor)
//!
//! ```
//! use soroban_sdk::{contract, contractimpl, BytesN, ContractExecutable, Env, Symbol};
//!
//! const DEPLOYED_WASM: &[u8] = include_bytes!("../doctest_fixtures/contract.wasm");
//!
//! #[contract]
//! pub struct Contract;
//!
//! #[contractimpl]
//! impl Contract {
//!     pub fn deploy(env: Env, wasm_hash: BytesN<32>) {
//!         // WARNING: In this example the salt is fixed, so this deployment
//!         // targets a single address and deployment can only occur once.
//!         // Deployment consumes the address permanently, and the caller
//!         // chooses the Wasm. If only authorized users should deploy and
//!         // allocate the address, require auth here.
//!         let salt = [0u8; 32];
//!         let deployer = env.deployer().with_current_contract(salt);
//!         let contract_address = deployer.deploy_contract(ContractExecutable::Wasm(wasm_hash), ());
//!         // ...
//!     }
//! }
//!
//! #[test]
//! fn test() {
//! # }
//! # #[cfg(feature = "testutils")]
//! # fn main() {
//!     let env = Env::default();
//!     let contract_address = env.register(Contract, ());
//!     let contract = ContractClient::new(&env, &contract_address);
//!     // Upload the contract code before deploying its instance.
//!     let wasm_hash = env.deployer().upload_contract_wasm(DEPLOYED_WASM);
//!     contract.deploy(&wasm_hash);
//! }
//! # #[cfg(not(feature = "testutils"))]
//! # fn main() { }
//! ```
//!
//! #### Deploy a contract with a multi-argument constructor
//!
//! ```
//! use soroban_sdk::{contract, contractimpl, BytesN, ContractExecutable, Env, Symbol, IntoVal};
//!
//! const DEPLOYED_WASM_WITH_CTOR: &[u8] = include_bytes!("../doctest_fixtures/contract_with_constructor.wasm");
//!
//! #[contract]
//! pub struct Contract;
//!
//! #[contractimpl]
//! impl Contract {
//!     pub fn deploy_with_constructor(env: Env, wasm_hash: BytesN<32>) {
//!         // WARNING: In this example the salt is fixed, so this deployment
//!         // targets a single address and deployment can only occur once.
//!         // Deployment consumes the address permanently, and the caller
//!         // chooses the Wasm. If only authorized users should deploy and
//!         // allocate the address, require auth here.
//!         let salt = [1u8; 32];
//!         let deployer = env.deployer().with_current_contract(salt);
//!         let contract_address = deployer.deploy_contract(
//!              ContractExecutable::Wasm(wasm_hash),
//!              (1_u32, 2_i64),
//!         );
//!         // ...
//!     }
//! }
//!
//! #[test]
//! fn test() {
//! # }
//! # #[cfg(feature = "testutils")]
//! # fn main() {
//!     let env = Env::default();
//!     let contract_address = env.register(Contract, ());
//!     let contract = ContractClient::new(&env, &contract_address);
//!     // Upload the contract code before deploying its instance.
//!     let wasm_hash = env.deployer().upload_contract_wasm(DEPLOYED_WASM_WITH_CTOR);
//!     contract.deploy_with_constructor(&wasm_hash);
//! }
//! # #[cfg(not(feature = "testutils"))]
//! # fn main() { }
//! ```
//!
//! #### Deploy a contract that uses an executable reference
//!
//! A contract can be deployed with an executable that references a contract data entry
//! containing a Wasm hash, instead of a direct Wasm hash. The contract that owns the data
//! entry can update it, causing all contracts that reference it to use the new Wasm hash
//! value. See [ExecutableRefs] for details on the entries.
//!
//! ```
//! use soroban_sdk::{
//!     contract, contractimpl, Address, BytesN, ContractExecutable, ContractExecutableRef, Env,
//!     String,
//! };
//!
//! const DEPLOYED_WASM: &[u8] = include_bytes!("../doctest_fixtures/contract.wasm");
//!
//! #[contract]
//! pub struct Contract;
//!
//! #[contractimpl]
//! impl Contract {
//!     /// Publish the executable reference entry, keyed by `name`, pointing
//!     /// at `wasm_hash`. Calling this for an existing executable reference
//!     /// entry will cause all contracts using the executable reference entry
//!     /// as their executable to use the new `wasm_hash`, so a real contract
//!     /// must restrict who can call this.
//!     pub fn publish(env: Env, name: String, wasm_hash: BytesN<32>) {
//!         env.executable_refs().set(&name, &wasm_hash);
//!     }
//!
//!     /// Deploy a contract using the executable reference entry keyed by `name`.
//!     pub fn deploy(env: Env, name: String) -> Address {
//!         // WARNING: In this example the salt is fixed, so this deployment
//!         // targets a single address and deployment can only occur once.
//!         // Deployment consumes the address permanently, and the caller
//!         // chooses the executable reference. If only authorized users
//!         // should deploy and allocate the address, require auth here.
//!         let salt = [0u8; 32];
//!         let deployer = env.deployer().with_current_contract(salt);
//!         deployer.deploy_contract(
//!             ContractExecutable::ExternalRef(ContractExecutableRef {
//!                 owner: env.current_contract_address(),
//!                 tag: name,
//!             }),
//!             (),
//!         )
//!     }
//! }
//!
//! #[test]
//! fn test() {
//! # }
//! # #[cfg(feature = "testutils")]
//! # fn main() {
//!     let env = Env::default();
//!     let contract_address = env.register(Contract, ());
//!     let contract = ContractClient::new(&env, &contract_address);
//!     // Upload the contract code before deploying its instance.
//!     let wasm_hash = env.deployer().upload_contract_wasm(DEPLOYED_WASM);
//!     let name = String::from_str(&env, "fleet");
//!     contract.publish(&name, &wasm_hash);
//!     contract.deploy(&name);
//! }
//! # #[cfg(not(feature = "testutils"))]
//! # fn main() { }
//! ```
//!
//! #### Derive before deployment what the address of a contract will be
//!
//! ```
//! use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, Symbol, IntoVal};
//!
//! #[contract]
//! pub struct Contract;
//!
//! #[contractimpl]
//! impl Contract {
//!     pub fn deploy_contract_address(env: Env) -> Address {
//!         let salt = [1u8; 32];
//!         let deployer = env.deployer().with_current_contract(salt);
//!         // Deployed contract address is deterministic and can be accessed
//!         // before deploying the contract. It is derived from the deployer
//!         // (the current contract's address) and the salt passed in above.
//!         deployer.deployed_address()
//!     }
//! }
//!
//! #[test]
//! fn test() {
//! # }
//! # #[cfg(feature = "testutils")]
//! # fn main() {
//!     let env = Env::default();
//!     let contract_address = env.register(Contract, ());
//!     let contract = ContractClient::new(&env, &contract_address);
//!     assert_eq!(
//!         contract.deploy_contract_address(),
//!         Address::from_str(&env, "CBESJIMX7J53SWJGJ7WQ6QTLJI4S5LPPJNC2BNVD63GIKAYCDTDOO322"),
//!     );
//! }
//! # #[cfg(not(feature = "testutils"))]
//! # fn main() { }
//! ```

use crate::{
    env::internal::{ContractTtlExtension, Env as _},
    unwrap::UnwrapInfallible,
    Address, Bytes, BytesN, ConstructorArgs, ContractExecutable, ContractExecutableRef, Env,
    IntoVal,
};

#[cfg(doc)]
use crate::executable_refs::ExecutableRefs;

/// Deployer provides access to deploying contracts.
pub struct Deployer {
    env: Env,
}

impl Deployer {
    pub(crate) fn new(env: &Env) -> Deployer {
        Deployer { env: env.clone() }
    }

    pub fn env(&self) -> &Env {
        &self.env
    }

    /// Get a deployer that deploys contract that derive the contract IDs
    /// from the current contract and provided salt.
    pub fn with_current_contract(
        &self,
        salt: impl IntoVal<Env, BytesN<32>>,
    ) -> DeployerWithAddress {
        DeployerWithAddress {
            env: self.env.clone(),
            address: self.env.current_contract_address(),
            salt: salt.into_val(&self.env),
        }
    }

    /// Get a deployer that deploys contracts that derive the contract ID
    /// from the provided address and salt.
    ///
    /// The deployer address must authorize all the deployments.
    pub fn with_address(
        &self,
        address: Address,
        salt: impl IntoVal<Env, BytesN<32>>,
    ) -> DeployerWithAddress {
        DeployerWithAddress {
            env: self.env.clone(),
            address,
            salt: salt.into_val(&self.env),
        }
    }

    /// Get a deployer that deploys an instance of Stellar Asset Contract
    /// corresponding to the provided serialized asset.
    ///
    /// `serialized_asset` is the Stellar `Asset` XDR serialized to bytes. Refer
    /// to `[soroban_sdk::xdr::Asset]`
    pub fn with_stellar_asset(
        &self,
        serialized_asset: impl IntoVal<Env, Bytes>,
    ) -> DeployerWithAsset {
        DeployerWithAsset {
            env: self.env.clone(),
            serialized_asset: serialized_asset.into_val(&self.env),
        }
    }

    /// Upload the contract Wasm code to the network.
    ///
    /// Returns the hash of the uploaded Wasm that can be then used for
    /// the contract deployment.
    /// ### Examples
    /// ```
    /// use soroban_sdk::{BytesN, Env};
    ///
    /// const WASM: &[u8] = include_bytes!("../doctest_fixtures/contract.wasm");
    ///
    /// #[test]
    /// fn test() {
    /// # }
    /// # fn main() {
    ///     let env = Env::default();
    ///     env.deployer().upload_contract_wasm(WASM);
    /// }
    /// ```
    pub fn upload_contract_wasm(&self, contract_wasm: impl IntoVal<Env, Bytes>) -> BytesN<32> {
        self.env
            .upload_wasm(contract_wasm.into_val(&self.env).to_object())
            .unwrap_infallible()
            .into_val(&self.env)
    }

    /// Replaces the executable of the current contract with the provided Wasm.
    ///
    /// The Wasm blob identified by the `wasm_hash` has to be already present
    /// in the ledger (uploaded via `[Deployer::upload_contract_wasm]`).
    ///
    /// The function won't do anything immediately. The contract executable
    /// will only be updated after the invocation has successfully finished.
    #[deprecated(note = "use update_current_contract")]
    pub fn update_current_contract_wasm(&self, wasm_hash: impl IntoVal<Env, BytesN<32>>) {
        self.env
            .update_current_contract_wasm(wasm_hash.into_val(&self.env).to_object())
            .unwrap_infallible();
    }

    /// Replaces the executable of the current contract with the provided
    /// executable.
    ///
    /// For [ContractExecutable::Wasm], the Wasm blob identified by the Wasm
    /// hash has to be already present in the ledger (uploaded via
    /// [Deployer::upload_contract_wasm]).
    ///
    /// For [ContractExecutable::ExternalRef], the executable is read from the
    /// owner's executable reference entry keyed by the tag, a persistent
    /// contract data entry containing a Wasm hash. The entry has to already
    /// exist, or this panics. See [ExecutableRefs] for details on the entries
    /// and how a contract manages the entries it owns.
    ///
    /// **Important**: for [ContractExecutable::ExternalRef], the owner now
    /// controls and can update the Wasm of the current contract. The owner
    /// may be the current contract itself.
    ///
    /// The function won't do anything immediately. The contract executable
    /// will only be updated after the invocation has successfully finished.
    pub fn update_current_contract(&self, executable: ContractExecutable) {
        let env = &self.env;
        match executable {
            ContractExecutable::Wasm(wasm_hash) => {
                env.update_current_contract_wasm(wasm_hash.to_object())
                    .unwrap_infallible();
            }
            ContractExecutable::ExternalRef(ContractExecutableRef { owner, tag }) => {
                let tag = env
                    .create_executable_tag(tag.to_object())
                    .unwrap_infallible();
                env.update_current_contract_executable_ref(owner.to_object(), tag)
                    .unwrap_infallible();
            }
        }
    }

    /// Extends the TTL of the instance, code, and any executable reference entry needed to resolve
    /// the code, only if the TTL for the provided contract is below `threshold` ledgers. The TTL
    /// will then become `extend_to`. Note that the `threshold` check and TTL extensions are done
    /// for both the contract code and contract instance, so it's possible that one is bumped but
    /// not the other depending on what the current TTL's are.
    ///
    /// The TTL is the number of ledgers between the current ledger and the final ledger the data
    /// can still be accessed.
    ///
    /// If `extend_to` is large enough that the current ledger sequence number plus `extend_to`
    /// overflows a `u32`, the behaviour depends on the protocol version of the network the
    /// contract is running on, regardless of the SDK version the contract was built with:
    /// - Prior to protocol 29, the call fails with an internal error.
    /// - From protocol 29, the TTL is extended to the max TTL, the same as for any other
    ///   `extend_to` greater than the max TTL.
    pub fn extend_ttl(&self, contract_address: Address, threshold: u32, extend_to: u32) {
        self.env
            .extend_contract_instance_and_code_ttl(
                contract_address.to_object(),
                threshold.into(),
                extend_to.into(),
            )
            .unwrap_infallible();
    }

    /// Extend the TTL of the contract instance.
    ///
    /// Same as [`extend_ttl`](Self::extend_ttl) but only for contract instance.
    pub fn extend_ttl_for_contract_instance(
        &self,
        contract_address: Address,
        threshold: u32,
        extend_to: u32,
    ) {
        self.env
            .extend_contract_instance_ttl(
                contract_address.to_object(),
                threshold.into(),
                extend_to.into(),
            )
            .unwrap_infallible();
    }

    /// Extend the TTL of the contract code and any executable reference entry
    /// needed to resolve the code.
    ///
    /// Same as [`extend_ttl`](Self::extend_ttl) but only for contract code.
    pub fn extend_ttl_for_code(&self, contract_address: Address, threshold: u32, extend_to: u32) {
        self.env
            .extend_contract_code_ttl(
                contract_address.to_object(),
                threshold.into(),
                extend_to.into(),
            )
            .unwrap_infallible();
    }

    /// Extends the TTL of the instance, code, and any executable reference entry needed to resolve
    /// the code to be up to `extend_to` ledgers. The extension only happens if it exceeds
    /// `min_extension` ledgers, otherwise this is a no-op. The amount of extension will not exceed
    /// `max_extension` ledgers.
    ///
    /// Note that the extension is applied to both the contract code and contract instance,
    /// so it's possible that one is extended but not the other depending on their current TTLs.
    ///
    /// The TTL is the number of ledgers between the current ledger and the final ledger the data
    /// can still be accessed.
    pub fn extend_ttl_with_limits(
        &self,
        contract_address: Address,
        extend_to: u32,
        min_extension: u32,
        max_extension: u32,
    ) {
        self.env
            .extend_contract_instance_and_code_ttl_v2(
                contract_address.to_object(),
                ContractTtlExtension::InstanceAndCode,
                extend_to.into(),
                min_extension.into(),
                max_extension.into(),
            )
            .unwrap_infallible();
    }

    /// Extend the TTL of the contract instance with limits on the extension.
    ///
    /// Same as [`extend_ttl_with_limits`](Self::extend_ttl_with_limits) but only for contract instance.
    pub fn extend_ttl_for_contract_instance_with_limits(
        &self,
        contract_address: Address,
        extend_to: u32,
        min_extension: u32,
        max_extension: u32,
    ) {
        self.env
            .extend_contract_instance_and_code_ttl_v2(
                contract_address.to_object(),
                ContractTtlExtension::Instance,
                extend_to.into(),
                min_extension.into(),
                max_extension.into(),
            )
            .unwrap_infallible();
    }

    /// Extend the TTL of the contract code with limits on the extension.
    ///
    /// Same as [`extend_ttl_with_limits`](Self::extend_ttl_with_limits) but only for contract code.
    pub fn extend_ttl_for_code_with_limits(
        &self,
        contract_address: Address,
        extend_to: u32,
        min_extension: u32,
        max_extension: u32,
    ) {
        self.env
            .extend_contract_instance_and_code_ttl_v2(
                contract_address.to_object(),
                ContractTtlExtension::Code,
                extend_to.into(),
                min_extension.into(),
                max_extension.into(),
            )
            .unwrap_infallible();
    }
}

/// A deployer that deploys a contract that has its ID derived from the provided
/// address and salt.
pub struct DeployerWithAddress {
    env: Env,
    address: Address,
    salt: BytesN<32>,
}

impl DeployerWithAddress {
    /// Return the address of the contract defined by the deployer.
    ///
    /// This function can be called at anytime, before or after the contract is
    /// deployed, because contract addresses are deterministic.
    pub fn deployed_address(&self) -> Address {
        self.env
            .get_contract_id(self.address.to_object(), self.salt.to_object())
            .unwrap_infallible()
            .into_val(&self.env)
    }

    /// Deploy a contract that uses Wasm executable with provided hash.
    ///
    /// The address of the deployed contract is defined by the deployer address
    /// and provided salt.
    ///
    /// Returns the deployed contract's address.
    #[deprecated(note = "use deploy_contract")]
    pub fn deploy(&self, wasm_hash: impl IntoVal<Env, BytesN<32>>) -> Address {
        let env = &self.env;
        let address_obj = env
            .create_contract(
                self.address.to_object(),
                wasm_hash.into_val(env).to_object(),
                self.salt.to_object(),
            )
            .unwrap_infallible();
        unsafe { Address::unchecked_new(env.clone(), address_obj) }
    }

    /// Deploy a contract that uses Wasm executable with provided hash.
    ///
    /// The constructor args will be passed to the contract's constructor. Pass
    /// `()` for contract's with no constructor or a constructor with zero
    /// arguments.
    ///
    /// The address of the deployed contract is defined by the deployer address
    /// and provided salt.
    ///
    /// Returns the deployed contract's address.
    #[deprecated(note = "use deploy_contract")]
    pub fn deploy_v2<A>(
        &self,
        wasm_hash: impl IntoVal<Env, BytesN<32>>,
        constructor_args: A,
    ) -> Address
    where
        A: ConstructorArgs,
    {
        let env = &self.env;
        let address_obj = env
            .create_contract_with_constructor(
                self.address.to_object(),
                wasm_hash.into_val(env).to_object(),
                self.salt.to_object(),
                constructor_args.into_val(env).to_object(),
            )
            .unwrap_infallible();
        unsafe { Address::unchecked_new(env.clone(), address_obj) }
    }

    /// Deploy a contract that uses the provided executable.
    ///
    /// For [ContractExecutable::Wasm], the Wasm blob identified by the Wasm
    /// hash has to be already present in the ledger (uploaded via
    /// [Deployer::upload_contract_wasm]).
    ///
    /// For [ContractExecutable::ExternalRef], the executable is read from the
    /// owner's executable reference entry keyed by the tag, a persistent
    /// contract data entry containing a Wasm hash. The entry has to already
    /// exist, or this panics. See [ExecutableRefs] for details on the entries
    /// and how a contract manages the entries it owns.
    ///
    /// **Important**: for [ContractExecutable::ExternalRef], the owner
    /// controls and can update the Wasm of the deployed contract.
    ///
    /// The constructor args will be passed to the contract's constructor. Pass
    /// `()` for contracts with no constructor or a constructor with zero
    /// arguments.
    ///
    /// The address of the deployed contract is defined by the deployer address
    /// and provided salt.
    ///
    /// Returns the deployed contract's address.
    pub fn deploy_contract<A>(&self, executable: ContractExecutable, constructor_args: A) -> Address
    where
        A: ConstructorArgs,
    {
        let env = &self.env;
        let address_obj = match executable {
            ContractExecutable::Wasm(wasm_hash) => env
                .create_contract_with_constructor(
                    self.address.to_object(),
                    wasm_hash.to_object(),
                    self.salt.to_object(),
                    constructor_args.into_val(env).to_object(),
                )
                .unwrap_infallible(),
            ContractExecutable::ExternalRef(ContractExecutableRef { owner, tag }) => {
                let tag = env
                    .create_executable_tag(tag.to_object())
                    .unwrap_infallible();
                env.create_external_ref_contract(
                    self.address.to_object(),
                    owner.to_object(),
                    tag,
                    self.salt.to_object(),
                    constructor_args.into_val(env).to_object(),
                )
                .unwrap_infallible()
            }
        };
        unsafe { Address::unchecked_new(env.clone(), address_obj) }
    }
}

pub struct DeployerWithAsset {
    env: Env,
    serialized_asset: Bytes,
}

impl DeployerWithAsset {
    /// Return the address of the contract defined by the deployer.
    ///
    /// This function can be called at anytime, before or after the contract is
    /// deployed, because contract addresses are deterministic.
    pub fn deployed_address(&self) -> Address {
        self.env
            .get_asset_contract_id(self.serialized_asset.to_object())
            .unwrap_infallible()
            .into_val(&self.env)
    }

    pub fn deploy(&self) -> Address {
        self.env
            .create_asset_contract(self.serialized_asset.to_object())
            .unwrap_infallible()
            .into_val(&self.env)
    }
}

#[cfg(any(test, feature = "testutils"))]
#[cfg_attr(feature = "docs", doc(cfg(feature = "testutils")))]
mod testutils {
    use crate::deploy::Deployer;
    use crate::Address;

    impl crate::testutils::Deployer for Deployer {
        fn get_contract_instance_ttl(&self, contract: &Address) -> u32 {
            self.env
                .host()
                .get_contract_instance_live_until_ledger(contract.to_object())
                .unwrap()
                .checked_sub(self.env.ledger().sequence())
                .unwrap()
        }

        fn get_contract_code_ttl(&self, contract: &Address) -> u32 {
            self.env
                .host()
                .get_contract_code_live_until_ledger(contract.to_object())
                .unwrap()
                .checked_sub(self.env.ledger().sequence())
                .unwrap()
        }
    }
}
