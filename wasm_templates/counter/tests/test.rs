use tari_template_test_tooling::{TemplateTest, transaction::args};

#[test]
fn it_works() {
    let mut test = TemplateTest::my_crate();

    let counter_template = test.get_template_address("{{ project-name | upper_camel_case }}");

    test.execute_expect_success(
        test.transaction()
            .allocate_component_address("addr")
            .call_function(counter_template, "with_address", args![Workspace("addr")])
            .call_method("addr", "value", args![])
            .call_method("addr", "increase", args![])
            .call_method("addr", "increase_by", args![100])
            .call_method("addr", "value", args![])
            .build_and_seal(test.secret_key()),
        vec![test.owner_proof()]
    );

    let v = test.expect_return::<u32>(2);
    assert_eq!(v, 0);
    let v = test.expect_return::<u32>(5);
    assert_eq!(v, 101);
}

#[test]
fn new_and_with_address_allow_non_owner_reads_and_increments_and_guard_overflow() {
    let mut test = TemplateTest::my_crate();
    let counter_template = test.get_template_address("{{ project-name | upper_camel_case }}");

    let (_creator_account, creator_proof, creator_key) = test.create_funded_account();
    let (_caller_account, caller_proof, caller_key) = test.create_funded_account();

    // Instantiate via `new` under `creator_key`
    test.execute_expect_success(
        test.transaction()
            .call_function(counter_template, "new", args![])
            .build_and_seal(&creator_key),
        vec![creator_proof.clone()],
    );
    let counter_from_new = test.expect_return::<tari_template_lib::types::ComponentAddress>(0);

    // An independent account must be able to read and increment the counter
    test.execute_expect_success(
        test.transaction()
            .call_method(counter_from_new, "value", args![])
            .call_method(counter_from_new, "increase", args![])
            .call_method(counter_from_new, "increase_by", args![41u32])
            .call_method(counter_from_new, "value", args![])
            .build_and_seal(&caller_key),
        vec![caller_proof.clone()],
    );
    assert_eq!(test.expect_return::<u32>(0), 0);
    assert_eq!(test.expect_return::<u32>(3), 42);

    // Instantiate via `with_address` under `creator_key` and verify non-owner access + overflow guard
    test.execute_expect_success(
        test.transaction()
            .allocate_component_address("allocated_counter")
            .call_function(
                counter_template,
                "with_address",
                args![Workspace("allocated_counter")],
            )
            .build_and_seal(&creator_key),
        vec![creator_proof],
    );
    let counter_with_addr = test.expect_return::<tari_template_lib::types::ComponentAddress>(1);

    test.execute_expect_success(
        test.transaction()
            .call_method(counter_with_addr, "increase", args![])
            .call_method(counter_with_addr, "value", args![])
            .build_and_seal(&caller_key),
        vec![caller_proof.clone()],
    );
    assert_eq!(test.expect_return::<u32>(1), 1);

    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(counter_with_addr, "increase_by", args![u32::MAX])
            .build_and_seal(&caller_key),
        vec![caller_proof],
    );
    tari_template_test_tooling::support::assert_error::assert_reject_reason(reason, "value overflowed");
}
