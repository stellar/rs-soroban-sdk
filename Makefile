LIB_CRATES = $(shell cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.publish == null) | .name' | tr '\n' ' ')
TEST_CRATES = $(shell cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name | startswith("test_")) | .name' | tr '\n' ' ')

MSRV = $(shell cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "soroban-sdk") | .rust_version')
TEST_CRATES_RUSTUP_TOOLCHAIN?=$(MSRV)

# Build the test wasms inside a docker container so that the wasms are the same
# regardless of the host building them. Set TEST_WASMS_BUILD_WITH_DOCKER to
# empty to build on the host instead, e.g. where docker cannot run linux
# containers. The workspace is mounted read-only with its target dir mounted
# writable, so the wasms are built in place, and the rustup and cargo caches
# are kept in docker volumes. The docker build uses --locked and fails if
# Cargo.lock is out of date rather than updating it like the host build does.
TEST_WASMS_BUILD_WITH_DOCKER?=1

VERSION_MAJOR = $(shell cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "soroban-sdk") | .version | split(".")[0]')

CARGO_DOC_ARGS?=--open

default: test

doc: fmt
	cargo test --doc $(foreach c,$(LIB_CRATES),--package $(c)) --features testutils,alloc,hazmat
	$(MAKE) doc-only

# Build the docs for all the library crates, without running the doc tests.
doc-only:
	cargo +nightly doc --no-deps $(foreach c,$(LIB_CRATES),--package $(c)) --all-features $(CARGO_DOC_ARGS)

test: fmt build-test-wasms test-only

# Run tests. 
# The docs feature is excluded because it is a market for docs builds. The
# hazmat granular features are excluded because all hazmat features are tested
# together with the umbrella hazmat feature.
test-only:
	STELLAR_CLI_VERSION=$(VERSION_MAJOR).0.0 \
		cargo hack --feature-powerset --ignore-unknown-features --features testutils \
			--exclude-features docs \
			--exclude-features hazmat-crypto \
			--exclude-features hazmat-address \
			test

build: build-libs build-test-wasms

build-libs: fmt
	cargo hack build --release $(foreach c,$(LIB_CRATES),--package $(c))

build-test-wasms: fmt
	# Build the test wasms with MSRV by default, with some meta disabled for
	# binary stability for tests. The spec shaking v2 var is for the
	# test_spec_shaking_v2 contract, built with soroban-sdk 29.0.1, which needs it.
ifeq ($(TEST_WASMS_BUILD_WITH_DOCKER),)
	for c in $(TEST_CRATES); do \
		echo "cargo build --release --target wasm32v1-none --package $$c"; \
		STELLAR_CLI_VERSION=$(VERSION_MAJOR).0.0 \
		SOROBAN_SDK_BUILD_SYSTEM_SUPPORTS_SPEC_SHAKING_V2=1 \
		RUSTUP_TOOLCHAIN=$(TEST_CRATES_RUSTUP_TOOLCHAIN) \
		RUSTFLAGS='--cfg soroban_sdk_internal_no_rssdkver_meta' \
			cargo build --release --target wasm32v1-none --package $$c || exit 1; \
	done
else
	mkdir -p target
	docker run --rm \
		--platform linux/amd64 \
		-v "$(CURDIR)":/workspace:ro \
		-v "$(CURDIR)/target":/workspace/target \
		-v soroban-sdk-test-wasms-rustup-linux-amd64:/usr/local/rustup \
		-v soroban-sdk-test-wasms-cargo-registry:/usr/local/cargo/registry \
		-v soroban-sdk-test-wasms-cargo-git:/usr/local/cargo/git \
		-w /workspace \
		-e STELLAR_CLI_VERSION=$(VERSION_MAJOR).0.0 \
		-e SOROBAN_SDK_BUILD_SYSTEM_SUPPORTS_SPEC_SHAKING_V2=1 \
		-e RUSTUP_TOOLCHAIN=$(TEST_CRATES_RUSTUP_TOOLCHAIN) \
		-e RUSTFLAGS='--cfg soroban_sdk_internal_no_rssdkver_meta' \
		rust:$(MSRV) \
		sh -c ' \
			set -e; \
			trap "chown -R $(shell id -u):$(shell id -g) /workspace/target" EXIT; \
			rustup toolchain install $(TEST_CRATES_RUSTUP_TOOLCHAIN) --profile minimal --target wasm32v1-none; \
			for c in $(TEST_CRATES); do \
				echo "cargo build --locked --release --target wasm32v1-none --package $$c"; \
				cargo build --locked --release --target wasm32v1-none --package $$c; \
			done; \
		'
endif
	cd target/wasm32v1-none/release/ && \
		for i in *.wasm ; do \
			ls -l "$$i"; \
		done

# Builds the fuzz tests. Requires cargo-fuzz and cargo-afl.
build-fuzz:
	cd soroban-spec/fuzz && cargo +nightly fuzz check
	cd tests/fuzz/fuzz && cargo +nightly fuzz check
	cd tests/fuzz_afl/fuzz && cargo afl build

fuzz-corpus:
	cd soroban-spec/fuzz && targets=$$(cargo +nightly fuzz list) && for t in $$targets ; do cargo +nightly fuzz run $$t -- -runs=0 || exit 1 ; done

readme:
	cd soroban-sdk \
		&& cargo +nightly rustdoc --features testutils -- -Zunstable-options -wjson \
		&& cat ../target/doc/soroban_sdk.json \
		| jq -r '.index[.root|tostring].docs' \
		> README.md

# Expands the generated code within each test vector contract that lives in the
# tests/ directory. Serves to surface visible changes in generated code that
# may not be obvious when making changes to sdk macros.
expand-tests: build-test-wasms
	rm -fr tests-expanded
	mkdir -p tests-expanded
	for package in $(TEST_CRATES); do \
		if [ "$$package" = "test_alloc" ]; then \
			continue; \
		fi; \
		echo "Expanding $$package for linux target including tests"; \
    RUSTUP_TOOLCHAIN=$(TEST_CRATES_RUSTUP_TOOLCHAIN) \
      RUSTFLAGS='--cfg soroban_sdk_internal_no_rssdkver_meta' \
      cargo expand --package $$package --tests --target x86_64-unknown-linux-gnu | rustfmt > tests-expanded/$${package}_tests.rs; \
		echo "Expanding $$package for wasm32v1-none target without tests"; \
    STELLAR_CLI_VERSION=$(VERSION_MAJOR).0.0 \
    SOROBAN_SDK_BUILD_SYSTEM_SUPPORTS_SPEC_SHAKING_V2=1 \
    RUSTUP_TOOLCHAIN=$(TEST_CRATES_RUSTUP_TOOLCHAIN) \
      RUSTFLAGS='--cfg soroban_sdk_internal_no_rssdkver_meta' \
			cargo expand --package $$package --release --target wasm32v1-none | rustfmt > tests-expanded/$${package}_wasm32v1-none.rs; \
	done

# Dumps the contractspecv0 section of each test vector contract in the tests/
# directory, as built by build-test-wasms and so before any spec shaking, as a
# pretty formatted JSON array of XDR-JSON values, sorted by kind and name then
# entry so that moving items around in the source does not reorder them. Serves
# to surface changes to the spec the SDK embeds, which the expanded code does
# not show because the spec is encoded from it rather than written out by it.
spec-snapshots: build-test-wasms
	$(MAKE) spec-snapshots-from-built-wasms

spec-snapshots-from-built-wasms:
	rm -fr tests-specs
	mkdir -p tests-specs
	for name in $(TEST_CRATES); do \
		wasm=target/wasm32v1-none/release/$$name.wasm; \
		[ -f "$$wasm" ] || continue; \
		echo "Dumping spec of $$name"; \
		cargo run --quiet --package spec-json -- $$wasm > tests-specs/$$name.json || exit 1; \
	done

# Writes the sizes of the example contracts built by the test-with-* workflows
# to the golden files in wasm-sizes/, and prints them as a markdown table. CI
# runs these and fails if the golden files change. To regenerate one locally,
# download the wasm-latest-* artifacts of a run of its workflow into
# WASM_SIZES_DIR, one directory per artifact, e.g.:
#
#     gh run download <run-id> --pattern 'wasm-latest-*' --dir wasm
#
# The OpenZeppelin contracts are built with cargo, so their specs are shaken
# first, as stellar contract build does. Shaking rewrites the wasms in place
# and is not repeatable, so run that target once on freshly downloaded wasms.
WASM_SIZES_DIR?=wasm

wasm-sizes-soroban-examples: wasm-sizes-artifact-names
	@.scripts/wasm-sizes.py 'Wasm sizes: soroban-examples' $(WASM_SIZES_DIR) wasm-sizes/soroban-examples.csv

wasm-sizes-openzeppelin-stellar-contracts: wasm-sizes-artifact-names
	@find $(WASM_SIZES_DIR) -name '*.wasm' -exec cargo run --quiet --package soroban-spec --features cli -- shake {} +
	@.scripts/wasm-sizes.py 'Wasm sizes: OpenZeppelin stellar-contracts' $(WASM_SIZES_DIR) wasm-sizes/openzeppelin-stellar-contracts.csv

# Strips the wasm-latest- prefix of the artifact directories, so that contracts
# are named by their example.
wasm-sizes-artifact-names:
	@mkdir -p wasm-sizes
	@for dir in $(WASM_SIZES_DIR)/wasm-latest-*; do \
		[ -d "$$dir" ] || continue; \
		mv "$$dir" "$(WASM_SIZES_DIR)/$${dir#$(WASM_SIZES_DIR)/wasm-latest-}"; \
	done

miri:
	RUST_BACKTRACE=1 \
	MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-strict-provenance" \
	PROPTEST_CASES=1 \
	cargo +nightly miri nextest run

fmt:
	cargo fmt --all

clean:
	cargo clean

msrv:
	@echo $(MSRV)

version-major:
	@echo $(VERSION_MAJOR)
