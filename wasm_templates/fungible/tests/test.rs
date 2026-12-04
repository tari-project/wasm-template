use tari_template_lib::prelude::{Amount, ComponentAddress};
use tari_template_test_tooling::TemplateTest;
use tari_template_test_tooling::transaction::args;

#[test]
fn test_fungible() {
    let mut template_test = TemplateTest::my_crate();
    let initial_supply = Amount::new(1_000_000_000_000);
    let fungible_component: ComponentAddress = template_test.call_function(
        "{{ project-name | upper_camel_case }}",
        "mint",
        args![initial_supply, "TEST"],
        vec![],
    );

    let (receiver_address, receiver_proof, receiver_secret_key) =
        template_test.create_empty_account();

    template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(fungible_component, "resource_address", args![])
            .put_last_instruction_output_on_workspace("resource_address")
            .call_method(fungible_component, "take_free_coins", args![100])
            .put_last_instruction_output_on_workspace("receiver_bucket")
            .call_method(receiver_address, "deposit", args![Workspace("receiver_bucket")])
            .call_method(fungible_component, "balance", args![])
            .call_method(receiver_address, "balance", args![Workspace("resource_address")])
            .build_and_seal(&receiver_secret_key),
        vec![receiver_proof],
    );

    let fungible_account_balance = template_test.expect_return::<Amount>(5);
    let receiver_balance = template_test.expect_return::<Amount>(6);
    assert_eq!(fungible_account_balance, initial_supply - Amount::new(100));
    assert_eq!(receiver_balance, 100);
}

#[test]
fn test_fungible_burn_coins() {
    let mut template_test = TemplateTest::my_crate();
    let initial_supply = Amount::new(1_000_000_000_000);
    let fungible_component: ComponentAddress = template_test.call_function(
        "{{ project-name | upper_camel_case }}",
        "mint",
        args![initial_supply, "TEST"],
        vec![],
    );

    let (_caller_address, caller_proof, caller_secret_key) = template_test.create_empty_account();
    let burned = Amount::new(250);

    template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(fungible_component, "burn_coins", args![burned])
            .call_method(fungible_component, "balance", args![])
            .call_method(fungible_component, "total_supply", args![])
            .build_and_seal(&caller_secret_key),
        vec![caller_proof],
    );

    let vault_balance = template_test.expect_return::<Amount>(1);
    let total_supply = template_test.expect_return::<Amount>(2);
    assert_eq!(vault_balance, initial_supply - burned);
    assert_eq!(total_supply, initial_supply - burned);
}
