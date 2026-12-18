#[test]
fn compile_fails() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile_fails/contract_non_unit_struct_errors.rs");
    t.compile_fail("tests/compile_fails/contracterror_case_name_length_errors.rs");
    t.compile_fail("tests/compile_fails/contractimpl_generic_self_type_errors.rs");
    t.compile_fail("tests/compile_fails/contractimpl_macro_item_errors.rs");
    t.compile_fail("tests/compile_fails/contractevent_contracterror_name_errors.rs");
    t.compile_fail("tests/compile_fails/contractevent_sparse_arg_errors.rs");
    t.compile_fail("tests/compile_fails/contractevent_topic_length_errors.rs");
    t.compile_fail("tests/compile_fails/contracttrait_cfg_errors.rs");
    t.compile_fail("tests/compile_fails/contracttrait_raw_cfg_errors.rs");
    t.compile_fail("tests/compile_fails/contracttrait_without_trait.rs");
    t.compile_fail("tests/compile_fails/contracttype_empty_struct_errors.rs");
    t.compile_fail("tests/compile_fails/contracttype_enum_int_case_name_length_errors.rs");
    t.compile_fail("tests/compile_fails/contracttype_lib_removed.rs");
    t.compile_fail("tests/compile_fails/export_arg_errors.rs");
    t.compile_fail("tests/compile_fails/hash_arg_errors.rs");
    t.compile_fail("tests/compile_fails/spec_name_length_errors.rs");
    t.compile_fail("tests/compile_fails/spec_type_def_bytesn_length_errors.rs");
    t.compile_fail("tests/compile_fails/spec_type_def_ambiguous_option_result_errors.rs");
    t.compile_fail("tests/compile_fails/spec_type_def_ambiguous_option_result_nested_errors.rs");
}
