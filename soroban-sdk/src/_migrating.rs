// NOTE FOR EDITORS: These migration guides describe the breaking changes
// between major versions and what a developer needs to change when upgrading
// the SDK from one major version to another. They are not a changelog: not
// every small change is captured here. This is the document a developer should
// read to understand what they need to change when upgrading.

//! # Migrating from v29 to v30
//!
//! - [Contracts must now be built with the `stellar contract build` command from a version of the
//!   stellar-cli of equal major version or greater][v30_cli_version].
//!
//! - [Duplicate type, event, and error names in specs are now identified and given unique names in
//!   the spec by adding numbers to the end of the names][v30_duplicate_names]. When upgrading the
//!   SDK on an existing contract that has duplicate names, you can expect to see the contract spec
//!   change.
//!
//! - [A `MuxedAddress` may now be a contract address with an id (CAP-84)][v30_muxed_contracts].
//!
//! - [Minor breaking changes][v30_minor_breaking_changes] that are unlikely to affect most
//!   contracts, but may require changes to some contracts, tests, or tools.
//!
//! The following changes are largely internal details, but are included here for visibility for
//! tool builders who may be inspecting Wasm and contract spec internal data.
//!
//! - [Changes were made to the soroban-sdk and the coupled stellar-cli so that the generation of
//!   the contract spec uses absolute names for types, and uses that information to optimise spec
//!   shaking. As a result, spec markers are now only included in the contract Wasm for spec entries
//!   that are events or errors triggered by panics][v30_spec_markers].
//!
//! - [The `spec_xdr` fns generated for types, events, errors, and functions return the spec entries
//!   as the SDK emits them, with fully qualified names, and not as they appear in a built
//!   contract][v30_spec_xdr_unprocessed]. The `xdr` fns of the `soroban-token-spec` and
//!   `stellar-asset-spec` crates now return their specs with names reduced, and the unprocessed
//!   specs are available from their `xdr_unprocessed` fns.
//!
//! [v30_cli_version]: v30_cli_version
//! [v30_duplicate_names]: v30_duplicate_names
//! [v30_minor_breaking_changes]: v30_minor_breaking_changes
//! [v30_muxed_contracts]: v30_muxed_contracts
//! [v30_spec_markers]: v30_spec_markers
//! [v30_spec_xdr_unprocessed]: v30_spec_xdr_unprocessed
//!
//! # Migrating from v28 to v29
//!
//! None
//!
//! # Migrating from v27 to v28
//!
//! 1. [Spec shaking is always on, and the `export` argument has been removed][v28_spec_shaking].
//!    The `experimental_spec_shaking_v2` feature is gone and the behaviour it enabled is now the
//!    only behaviour: the SDK emits a spec entry and a marker for every type and event, and the
//!    build system in the stellar-cli strips the entries that are not reachable from the contract
//!    boundary. Remove the `experimental_spec_shaking_v2` feature from the `soroban-sdk` dependency
//!    in `Cargo.toml` if it is enabled, remove any `export = ...` argument from [`contracttype`],
//!    [`contracterror`], and [`contractevent`] (it is now a compile error), and build contracts
//!    with `stellar contract build` from `stellar-cli` v25.2.0 or newer, which is now required.
//!
//! 2. [`contracttype` structs tolerate missing and additional map fields when
//!    unpacking][v28_contracttype_unpacking]. A field of the struct that is absent from the map
//!    unpacks as void, and so unpacks as `None` for an [`Option`] field, and errors for any other
//!    field. A key in the map that is not a field of the struct is ignored and discarded, and is
//!    lost if the value is packed and written back. Both were errors before. Packing is unchanged.
//!    No code changes are required for most contracts, but review any code that relied on unpacking
//!    failing to detect a mismatch.
//!
//! 3. [Each contract registered natively gets its own contract code
//!    entry][v28_native_contract_code], instead of all native contracts sharing a single empty Wasm
//!    entry. Tests that rely on native contracts sharing a code entry need updating, and test
//!    snapshot JSON files containing natively registered contracts change when upgrading. To test
//!    contract deployments where a single contract code entry is shared by multiple contracts,
//!    upload the contract once with the new [`Env::upload`] and deploy it multiple times with
//!    [`DeployerWithAddress::deploy_contract`].
//!
//! 4. [`DeployerWithAddress::deploy_contract`] and [`Deployer::update_current_contract`] replace
//!    [`DeployerWithAddress::deploy_v2`] and [`Deployer::update_current_contract_wasm`], which are
//!    deprecated. The new functions accept a [`ContractExecutable`], which is either a Wasm hash
//!    ([`ContractExecutable::Wasm`]) or a reference to an executable reference entry owned by a
//!    contract ([`ContractExecutable::ExternalRef`], see [`ExecutableRefs`]). The deprecated
//!    functions are unchanged and behave exactly as before. To migrate, wrap the Wasm hash in
//!    [`ContractExecutable::Wasm`].
//!
//!    ```
//!    use soroban_sdk::{
//!        contract, contractimpl, symbol_short, Address, BytesN, ContractExecutable, Env,
//!    };
//!
//!    #[contract]
//!    pub struct Contract;
//!
//!    #[contractimpl]
//!    impl Contract {
//!        pub fn __constructor(env: Env, admin: Address) {
//!            env.storage().instance().set(&symbol_short!("admin"), &admin);
//!        }
//!
//!        pub fn upgrade(env: Env, wasm_hash: BytesN<32>) {
//!            let admin: Address = env.storage().instance().get(&symbol_short!("admin")).unwrap();
//!            admin.require_auth();
//!            // 👇 👀 Replaces update_current_contract_wasm, and takes any executable.
//!            env.deployer()
//!                .update_current_contract(ContractExecutable::Wasm(wasm_hash));
//!        }
//!    }
//!
//!    #[test]
//!    fn test() {
//!    # }
//!    # #[cfg(feature = "testutils")]
//!    # fn main() {
//!        # use soroban_sdk::testutils::Address as _;
//!        let env = Env::default();
//!        let admin = Address::generate(&env);
//!        let contract_address = env.register(Contract, (&admin,));
//!        let contract = ContractClient::new(&env, &contract_address);
//!        // Upload the contract code before using it as the executable.
//!        const WASM: &[u8] = include_bytes!("../doctest_fixtures/contract.wasm");
//!        let wasm_hash = env.deployer().upload_contract_wasm(WASM);
//!        contract.mock_all_auths().upgrade(&wasm_hash);
//!    }
//!    # #[cfg(not(feature = "testutils"))]
//!    # fn main() { }
//!    ```
//!
//! 5. [Events with a map data format omit void fields when publishing][v28_contractevent_packing].
//!    A data field of a [`contractevent`] whose value is void (a `None` [`Option`], or the unit
//!    type `()`) is omitted from the published map instead of being written with a void value. Only
//!    events pack this way; a `contracttype` struct still writes all of its fields. An event that
//!    must keep publishing every field opts out with `#[contractevent(sparse = false)]`.
//!
//! 6. [Custom accounts see a new `ContractExecutable::ExternalRef` variant when authorizing
//!    deployments][v28_check_auth_executable]. The [`ContractExecutable`] passed to `__check_auth`
//!    in [`Context::CreateContractHostFn`] and [`Context::CreateContractWithCtorHostFn`] gains the
//!    [`ContractExecutable::ExternalRef`] variant. Custom accounts that match exhaustively on the
//!    executable need a new match arm, and decide whether to authorize deployments from executable
//!    references. Custom accounts built with an earlier SDK cannot unpack the new variant and will
//!    panic when attempting to unpack when the executable is an external ref.
//!
//! 7. [`Address::executable` resolves executable references, whose owner can change a contract's
//!    code][v28_executable_refs]. For a contract using a [`ContractExecutable::ExternalRef`],
//!    [`Address::executable`] returns `Executable::Wasm(hash)` with the hash resolved through the
//!    reference, and the result doesn't show the indirection. The owner of the reference entry, a
//!    third party, can change the contract's code at any time with [`ExecutableRefs::set`].
//!    Contracts that allowlist a counterparty by Wasm hash should check the hash right before each
//!    call to it instead of caching the decision. This change comes with protocol 28, not with the
//!    SDK version, so it applies to contracts built with any SDK version, including contracts
//!    already deployed.
//!
//! [`Env::upload`]: crate::Env::upload
//! [`Address::executable`]: crate::Address::executable
//! [`ExecutableRefs::set`]: crate::executable_refs::ExecutableRefs::set
//! [v28_executable_refs]: v28_executable_refs
//! [v28_contracttype_unpacking]: v28_contracttype_unpacking
//! [v28_contractevent_packing]: v28_contractevent_packing
//! [v28_check_auth_executable]: v28_check_auth_executable
//! [`Context::CreateContractHostFn`]: crate::auth::Context::CreateContractHostFn
//! [`Context::CreateContractWithCtorHostFn`]: crate::auth::Context::CreateContractWithCtorHostFn
//! [`ContractExecutable`]: crate::ContractExecutable
//! [`ContractExecutable::Wasm`]: crate::ContractExecutable::Wasm
//! [`ContractExecutable::ExternalRef`]: crate::ContractExecutable::ExternalRef
//! [`ExecutableRefs`]: crate::executable_refs::ExecutableRefs
//! [`DeployerWithAddress::deploy_contract`]: crate::deploy::DeployerWithAddress::deploy_contract
//! [`Deployer::update_current_contract`]: crate::deploy::Deployer::update_current_contract
//! [`Deployer::update_current_contract_wasm`]: crate::deploy::Deployer::update_current_contract_wasm
//!
//! # Migrating from v26 to v27
//!
//! 1. [`bytes!` and `bytesn!` no longer accept base10 (decimal) integer literals][v27_bytes_literals].
//!    Only hex (`0x`) and binary (`0b`) integer literals are supported. Rewrite any decimal literal
//!    passed to [`bytes!`] or [`bytesn!`] in hex or binary form (e.g. `bytes!(&env, 1)` becomes
//!    `bytes!(&env, 0x1)`). Array literals such as `bytes!(&env, [3, 2, 1])` are unaffected.
//!
//! 2. [The `export` argument is deprecated under the `experimental_spec_shaking_v2`
//!    feature][v27_export]. Under spec shaking v2 the final spec is determined by
//!    reachability from the contract boundary, so `export` no longer has any effect on
//!    [`contracttype`], [`contracterror`], or [`contractevent`] and now emits a deprecation
//!    warning. Remove `export = ...` from these annotations; it will be removed entirely in a
//!    future release. Default (v1) builds are unaffected.
//!
//! [`bytes!`]: crate::bytes
//! [`bytesn!`]: crate::bytesn
//! [`contracttype`]: crate::contracttype
//! [`contracterror`]: crate::contracterror
//! [`contractevent`]: crate::contractevent
//!
//! # Migrating from v25 to v26
//!
//! 1. Add support for [CAP-78: Host functions for performing limited TTL extensions](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0078.md).
//!    New `extend_ttl_with_limits` methods on [`Persistent`], [`Instance`], and
//!    [`Deployer`] provide bounded control over TTL extensions with `min_extension` and
//!    `max_extension` parameters.
//!
//! 2. Add support for [CAP-82: Checked 256-bit integer arithmetic host functions](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0082.md).
//!    New `checked_*` methods on [`U256`] and [`I256`] (`checked_add`, `checked_sub`,
//!    `checked_mul`, `checked_div`, `checked_pow`, `checked_rem_euclid`, `checked_shl`,
//!    `checked_shr`) return `Option` instead of panicking on overflow. Also adds
//!    `min_value` and `max_value` methods on [`U256`] and [`I256`] to fetch the
//!    value bounds of each type.
//!
//! 3. Add support for [CAP-80: Host functions for efficient ZK BN254 use cases](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0080.md).
//!    [`BN254`] gains scalar field arithmetic (`Fr` `Add`/`Sub`/`Mul` traits, `pow`, `inv`),
//!    multi-scalar multiplication (`g1_msm`), and curve validation (`g1_is_on_curve`).
//!    [`BLS12381`] gains `g1_is_on_curve` and `g2_is_on_curve`.
//!
//! 4. Add support for [CAP-79: Host functions for muxed address strkey conversions](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0079.md).
//!    New method [`MuxedAddress::to_strkey`] converts muxed addresses to Stellar strkey format.
//!
//! 5. Add support for [CAP-73: Allow SAC to create G-account balances](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0073.md).
//!    Update the [`StellarAssetInterface`] to include the new method [`StellarAssetInterface::trust`]. This method creates
//!    an unlimited trustline for the contract's asset, if applicable.
//!
//! [`Persistent`]: crate::storage::Persistent
//! [`Instance`]: crate::storage::Instance
//! [`Deployer`]: crate::deploy::Deployer
//! [`U256`]: crate::U256
//! [`I256`]: crate::I256
//! [`MuxedAddress::to_strkey`]: crate::MuxedAddress::to_strkey
//! [`StellarAssetInterface`]: crate::token::StellarAssetInterface
//! [`StellarAssetInterface::trust`]: crate::token::StellarAssetInterface::trust
//! [`BN254`]: crate::crypto::bn254
//! [`BLS12381`]: crate::crypto::bls12_381
//!
//! # Migrating from v23 to v25
//!
//! 1. [`Events::all()` return type changed from `Vec<(Address, Vec<Val>, Val)>` to `ContractEvents`][v25_event_testing].
//!    The new type supports the old comparison format, so most code will continue to work.
//!    New methods like `filter_by_contract()` and XDR comparison via `to_xdr()` are now available.
//!
//! 2. [BN254 (alt_bn128) elliptic curve support added][v25_bn254].
//!    Access via `env.crypto().bn254()` for G1/G2 point operations and pairing checks.
//!
//! 3. [Poseidon and Poseidon2 permutation functions added][v25_poseidon].
//!    Available via `CryptoHazmat` under the `hazmat-crypto` feature for advanced
//!    cryptographic use cases.
//!
//! 4. [`contracttrait` macro added for reusable contract interfaces][v25_contracttrait].
//!    Define traits with default implementations using `#[contracttrait]`, then implement them
//!    in contracts using `#[contractimpl(contracttrait)]`.
//!
//! 5. [Resource limit enforcement enabled by default in tests][v25_resource_limits].
//!    `Env::default()` now enforces Mainnet resource limits for contract invocations.
//!    Tests will fail if limits are exceeded. This provides early warning of contracts that
//!    may be too resource-heavy for Mainnet. If you see test failures after upgrading,
//!    use `env.cost_estimate().disable_resource_limits()` to opt-out while optimizing.
//!
//! [v25_contracttrait]: v25_contracttrait
//! [v25_resource_limits]: v25_resource_limits
//!
//! # Migrating from v22 to v23
//!
//! 1. [`contractevent` replaces `Events::publish`][v23_contractevent]
//!   
//! 2. [`MuxedAddress` replaces `Address` as the `to` of the `TokenInterface::transfer`].
//!    This change concerns `soroban-token-sdk` and is documented in detail in
//!    `soroban-token-sdk` crate migration guide.
//!
//! 3. [Accessing archived persistent entries in tests no longer results in a panic][v23_archived_testing],
//!    automatic restoration is emulated instead. Note, that instance storage is a
//!    persistent entry as well.
//!
//! # Migrating from v21 to v22
//!
//! 1. [`Env::register`] and [`Env::register_at`] replace [`Env::register_contract`] and [`Env::register_contract_wasm`].
//!
//!    [`register`] registers both native contracts previously registered with
//!    [`register_contract`] and Wasm contracts previously registered with
//!    [`register_contract_wasm`]. It accepts a tuple that is passed to the
//!    contracts constructor. Pass `()` if the contract has no constructor.
//!
//!    ```
//!    use soroban_sdk::{contract, contractimpl, Env};
//!
//!    #[contract]
//!    pub struct Contract;
//!
//!    #[contractimpl]
//!    impl Contract {
//!        // ..
//!    }
//!
//!    #[test]
//!    fn test() {
//!    # }
//!    # #[cfg(feature = "testutils")]
//!    # fn main() {
//!        let env = Env::default();
//!        let address = env.register(
//!            Contract,  // 👈 👀 The contract being registered, or a Wasm `&[u8]`.
//!            (),        // 👈 👀 The constructor arguments, or ().
//!        );
//!        // ..
//!    }
//!    # #[cfg(not(feature = "testutils"))]
//!    # fn main() { }
//!    ```
//!
//!    [`register_at`] registers both native contracts previously registered
//!    with [`register_contract`] and Wasm contracts previously registered with
//!    [`register_contract_wasm`], and allows setting the address that the
//!    contract is registered at. It accepts a tuple that is passed to the
//!    contracts constructor. Pass `()` if the contract has no constructor.
//!
//!    ```
//!    use soroban_sdk::{contract, contractimpl, Env, Address, testutils::Address as _};
//!
//!    #[contract]
//!    pub struct Contract;
//!
//!    #[contractimpl]
//!    impl Contract {
//!        // ..
//!    }
//!
//!    #[test]
//!    fn test() {
//!    # }
//!    # #[cfg(feature = "testutils")]
//!    # fn main() {
//!        let env = Env::default();
//!        let address = Address::generate(&env);
//!        env.register_at(
//!            &address,   // 👈 👀 The address to register the contract at.
//!            Contract,  // 👈 👀 The contract being registered, or a Wasm `&[u8]`.
//!            (),        // 👈 👀 The constructor arguments, or ().
//!        );
//!        // ..
//!    }
//!    # #[cfg(not(feature = "testutils"))]
//!    # fn main() { }
//!    ```
//!
//! 2. [`DeployerWithAddress::deploy_v2`] replaces [`DeployerWithAddress::deploy`].
//!
//!    [`deploy_v2`] is the same as [`deploy`], except it accepts a list of
//!    arguments to be passed to the contracts constructor that will be called
//!    when it is deployed. For deploying existing contracts that do not have
//!    constructors, pass `()`.
//!
//!    ```
//!    # #![allow(deprecated)]
//!    use soroban_sdk::{contract, contractimpl, BytesN, Env};
//!
//!    #[contract]
//!    pub struct Contract;
//!
//!    #[contractimpl]
//!    impl Contract {
//!        pub fn exec(env: Env, wasm_hash: BytesN<32>) {
//!            let salt = [0u8; 32];
//!            let deployer = env.deployer().with_current_contract(salt);
//!            // Pass `()` for contracts that have no contstructor, or have a
//!            // constructor and require no arguments. Pass arguments in a
//!            // tuple if any required.
//!            let contract_address = deployer.deploy_v2(wasm_hash, ());
//!        }
//!    }
//!
//!    #[test]
//!    fn test() {
//!    # }
//!    # #[cfg(feature = "testutils")]
//!    # fn main() {
//!        let env = Env::default();
//!        let contract_address = env.register(Contract, ());
//!        let contract = ContractClient::new(&env, &contract_address);
//!        // Upload the contract code before deploying its instance.
//!        const WASM: &[u8] = include_bytes!("../doctest_fixtures/contract.wasm");
//!        let wasm_hash = env.deployer().upload_contract_wasm(WASM);
//!        contract.exec(&wasm_hash);
//!    }
//!    # #[cfg(not(feature = "testutils"))]
//!    # fn main() { }
//!    ```
//!
//! 2. Deprecated [`fuzz_catch_panic`]. Use [`Env::try_invoke_contract`] and the `try_` client functions instead.
//!
//!    The `fuzz_catch_panic` function could be used in fuzz tests to catch a contract panic. Improved behavior can be found by invoking a contract with the `try_` variant of the invoke function contract clients.
//!
//!    ```
//!    use libfuzzer_sys::fuzz_target;
//!    use soroban_sdk::{contract, contracterror, contractimpl, Env, testutils::arbitrary::*};
//!
//!    #[contract]
//!    pub struct Contract;
//!
//!    #[contracterror]
//!    #[derive(Debug, PartialEq)]
//!    pub enum Error {
//!        Overflow = 1,
//!    }
//!
//!    #[contractimpl]
//!    impl Contract {
//!        pub fn add(x: u32, y: u32) -> Result<u32, Error> {
//!            x.checked_add(y).ok_or(Error::Overflow)
//!        }
//!    }
//!
//!    #[derive(Arbitrary, Debug)]
//!    pub struct Input {
//!        pub x: u32,
//!        pub y: u32,
//!    }
//!
//!    fuzz_target!(|input: Input| {
//!        let env = Env::default();
//!        let id = env.register(Contract, ());
//!        let client = ContractClient::new(&env, &id);
//!
//!        let result = client.try_add(&input.x, &input.y);
//!        match result {
//!            // Returned if the function succeeds, and the value returned is
//!            // the type expected.
//!            Ok(Ok(_)) => {}
//!            // Returned if the function succeeds, and the value returned is
//!            // NOT the type expected.
//!            Ok(Err(_)) => panic!("unexpected type"),
//!            // Returned if the function fails, and the error returned is
//!            // recognised as part of the contract errors enum.
//!            Err(Ok(_)) => {}
//!            // Returned if the function fails, and the error returned is NOT
//!            // recognised, or the contract panic'd.
//!            Err(Err(_)) => panic!("unexpected error"),
//!        }
//!    });
//!
//!    # fn main() { }
//!    ```
//!
//! 3. Events in test snapshots are now reduced to only contract events and system events. Diagnostic events will no longer appear in test snapshots.
//!
//!    This will cause all test snapshot JSON files generated by the SDK to change when upgrading to this major version of the SDK. The change should be isolated to events and should omit only diagnostic events.
//!
//! [`Env::register`]: crate::Env::register
//! [`register`]: crate::Env::register
//! [`Env::register_at`]: crate::Env::register_at
//! [`register_at`]: crate::Env::register_at
//! [`Env::register_contract`]: crate::Env::register_contract
//! [`register_contract`]: crate::Env::register_contract
//! [`Env::register_contract_wasm`]: crate::Env::register_contract_wasm
//! [`register_contract_wasm`]: crate::Env::register_contract_wasm
//! [`DeployerWithAddress::deploy_v2`]: crate::deploy::DeployerWithAddress::deploy_v2
//! [`deploy_v2`]: crate::deploy::DeployerWithAddress::deploy_v2
//! [`DeployerWithAddress::deploy`]: crate::deploy::DeployerWithAddress::deploy
//! [`deploy`]: crate::deploy::DeployerWithAddress::deploy
//! [`fuzz_catch_panic`]: crate::testutils::arbitrary::fuzz_catch_panic
//! [`Env::try_invoke_contract`]: crate::Env::try_invoke_contract
//!
//! # Migrating from v20 to v21
//!
//! 1. [`CustomAccountInterface::__check_auth`] function `signature_payload` parameter changes from type [`BytesN<32>`] to [`Hash<32>`].
//!
//!    The two types are ABI-compatible. [`Hash<32>`] contains a [`BytesN<32>`].
//!    For [`CustomAccountInterface::__check_auth`], the host constructs the
//!    `signature_payload`, so it is guaranteed to contain bytes produced by the
//!    host's authentication payload hash. This guarantee is specific to
//!    host-managed `__check_auth` invocations and does not apply to general
//!    contract entrypoint arguments.
//!
//!    To convert from a [`Hash<32>`] to a [`BytesN<32>`], use [`Hash<32>::to_bytes`] or [`Into::into`].
//!
//!    Current implementations of the interface will see a build error, and should change [`BytesN<32>`] to [`Hash<32>`].
//!
//!    ```
//!    use soroban_sdk::{
//!        auth::{Context, CustomAccountInterface}, contract,
//!        contracterror, contractimpl, crypto::Hash, Env,
//!        Vec,
//!    };
//!
//!    #[contract]
//!    pub struct Contract;
//!
//!    #[contracterror]
//!    pub enum Error {
//!        AnError = 1,
//!        // ...
//!    }
//!
//!    #[contractimpl]
//!    impl CustomAccountInterface for Contract {
//!        type Signature = ();
//!        type Error = Error;
//!
//!        fn __check_auth(
//!            env: Env,
//!            signature_payload: Hash<32>, // 👈 👀
//!            signatures: (),
//!            auth_contexts: Vec<Context>,
//!        ) -> Result<(), Self::Error> {
//!            // ...
//!    #       todo!()
//!        }
//!    }
//!
//!    # fn main() { }
//!    ```
//!
//! [`CustomAccountInterface::__check_auth`]: crate::auth::CustomAccountInterface::__check_auth
//! [`BytesN<32>`]: crate::BytesN
//! [`Hash<32>`]: crate::crypto::Hash
//! [`Hash<32>::to_bytes`]: crate::crypto::Hash::to_bytes

pub mod v23_archived_testing;
pub mod v23_contractevent;
pub mod v25_bn254;
pub mod v25_contracttrait;
pub mod v25_event_testing;
pub mod v25_poseidon;
pub mod v25_resource_limits;
pub mod v27_bytes_literals;
pub mod v27_export;
pub mod v28_check_auth_executable;
pub mod v28_contractevent_packing;
pub mod v28_contracttype_unpacking;
pub mod v28_executable_refs;
pub mod v28_native_contract_code;
pub mod v28_spec_shaking;
pub mod v30_cli_version;
pub mod v30_duplicate_names;
pub mod v30_minor_breaking_changes;
pub mod v30_muxed_contracts;
pub mod v30_spec_markers;
pub mod v30_spec_xdr_unprocessed;
