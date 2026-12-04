use tari_template_lib::types::{
    AccessRule, Amount, ComponentAddress, Metadata, NonFungibleAddress, ResourceAddress,
    access_rules::ResourceAuthAction, amount,
};
use tari_template_test_tooling::TemplateTest;
use tari_template_test_tooling::crypto::RistrettoSecretKey;
use tari_template_test_tooling::support::assert_error::assert_reject_reason;
use tari_template_test_tooling::transaction::args;

struct CreateMemeCoinResult {
    pub initial_supply: Amount,
    pub _admin_account_component: ComponentAddress,
    pub admin_account_proof: NonFungibleAddress,
    pub admin_account_secret: RistrettoSecretKey,
    pub meme_coin_component: ComponentAddress,
}

fn create_meme_coin(test: &mut TemplateTest) -> CreateMemeCoinResult {
    let initial_supply = 1_000_000_000_000u64;
    let (account_component, owner_proof, account_secret_key) = test.create_funded_account();

    // create new memecoin
    let memecoin_template_addr =
        test.get_template_address("{{ project-name | upper_camel_case }}");
    test.execute_expect_success(
        test.transaction()
            .call_function(
                memecoin_template_addr,
                "create",
                args![initial_supply, "meme", None::<String>, Metadata::new()],
            )
            .build_and_seal(&account_secret_key),
        vec![owner_proof.clone()],
    );

    let coin_component = test.expect_return::<ComponentAddress>(0);

    CreateMemeCoinResult {
        initial_supply: initial_supply.into(),
        _admin_account_component: account_component,
        admin_account_proof: owner_proof,
        admin_account_secret: account_secret_key,
        meme_coin_component: coin_component,
    }
}

#[test]
fn test_memecoin_owner_only_allowed_method() {
    let mut template_test = TemplateTest::my_crate();
    let meme_coin_result = create_meme_coin(&mut template_test);

    // make sure that admin only method is working
    let result = template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(meme_coin_result.meme_coin_component, "burn", args![10])
            .build_and_seal(&meme_coin_result.admin_account_secret),
        vec![meme_coin_result.admin_account_proof],
    );
    assert!(result.finalize.result.is_accept());

    // test if a new user can call it
    let (_, owner_proof, account_secret_key) = template_test.create_funded_account();
    let reject_reason = template_test.execute_expect_failure(
        template_test
            .transaction()
            .call_method(meme_coin_result.meme_coin_component, "burn", args![10])
            .build_and_seal(&account_secret_key),
        vec![owner_proof.clone()],
    );
    assert_reject_reason(reject_reason, "call component method 'burn'");
}

#[test]
fn test_memecoin_owner_transfer_coins() {
    let mut template_test = TemplateTest::my_crate();
    let meme_coin_result = create_meme_coin(&mut template_test);
    let (target_account_addr, _, _) = template_test.create_empty_account();

    let withdraw_amount = 10u64;

    let result = template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(
                meme_coin_result.meme_coin_component,
                "withdraw",
                args![withdraw_amount],
            )
            .put_last_instruction_output_on_workspace("withdrawn_bucket")
            .call_method(
                target_account_addr,
                "deposit",
                args![Workspace("withdrawn_bucket")],
            )
            .call_method(
                meme_coin_result.meme_coin_component,
                "vault_address",
                args![],
            )
            .put_last_instruction_output_on_workspace("coin_vault_address")
            .call_method(
                target_account_addr,
                "balance",
                args![Workspace("coin_vault_address")],
            )
            .call_method(meme_coin_result.meme_coin_component, "balance", args![])
            .build_and_seal(&meme_coin_result.admin_account_secret),
        vec![meme_coin_result.admin_account_proof],
    );
    assert!(result.finalize.result.is_accept());

    let target_account_memecoin_balance = template_test.expect_return::<Amount>(5);
    assert_eq!(target_account_memecoin_balance, withdraw_amount);

    let memecoin_balance = template_test.expect_return::<Amount>(6);
    assert_eq!(
        memecoin_balance,
        meme_coin_result.initial_supply - withdraw_amount
    );
}

#[test]
fn test_memecoin_owner_burn() {
    let mut template_test = TemplateTest::my_crate();
    let meme_coin_result = create_meme_coin(&mut template_test);

    let burned_amount = amount![100];

    let result = template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(
                meme_coin_result.meme_coin_component,
                "burn",
                args![burned_amount],
            )
            .call_method(meme_coin_result.meme_coin_component, "balance", args![])
            .build_and_seal(&meme_coin_result.admin_account_secret),
        vec![meme_coin_result.admin_account_proof],
    );
    assert!(result.finalize.result.is_accept());

    let memecoin_balance = template_test.expect_return::<Amount>(1);
    assert_eq!(
        memecoin_balance,
        meme_coin_result.initial_supply - burned_amount
    );
}

#[test]
fn test_memecoin_owner_mint() {
    let mut template_test = TemplateTest::my_crate();
    let meme_coin_result = create_meme_coin(&mut template_test);

    let deposited_amount = amount![100];

    let result = template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(
                meme_coin_result.meme_coin_component,
                "mint",
                args![deposited_amount],
            )
            .call_method(meme_coin_result.meme_coin_component, "balance", args![])
            .build_and_seal(&meme_coin_result.admin_account_secret),
        vec![meme_coin_result.admin_account_proof],
    );
    assert!(result.finalize.result.is_accept());

    let memecoin_balance = template_test.expect_return::<Amount>(1);
    assert_eq!(
        memecoin_balance,
        meme_coin_result.initial_supply + deposited_amount
    );
}

#[test]
fn test_memecoin_public_read_methods_and_owner_only_mutators() {
    let mut template_test = TemplateTest::my_crate();
    let meme_coin_result = create_meme_coin(&mut template_test);
    let (_, viewer_proof, viewer_secret) = template_test.create_funded_account();

    template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(
                meme_coin_result.meme_coin_component,
                "vault_address",
                args![],
            )
            .call_method(
                meme_coin_result.meme_coin_component,
                "total_supply",
                args![],
            )
            .call_method(meme_coin_result.meme_coin_component, "balance", args![])
            .build_and_seal(&viewer_secret),
        vec![viewer_proof.clone()],
    );

    let _resource_address = template_test.expect_return::<ResourceAddress>(0);
    let total_supply = template_test.expect_return::<Amount>(1);
    let balance = template_test.expect_return::<Amount>(2);
    assert_eq!(total_supply, meme_coin_result.initial_supply);
    assert_eq!(balance, meme_coin_result.initial_supply);

    for (method, call_args) in [
        ("withdraw", args![10u64]),
        ("mint", args![10u64]),
        (
            "update_access_rule",
            args![ResourceAuthAction::Burn, AccessRule::AllowAll],
        ),
    ] {
        let reject = template_test.execute_expect_failure(
            template_test
                .transaction()
                .call_method(meme_coin_result.meme_coin_component, method, call_args)
                .build_and_seal(&viewer_secret),
            vec![viewer_proof.clone()],
        );
        assert_reject_reason(reject, format!("call component method '{method}'"));
    }
}

#[test]
fn test_memecoin_owner_update_access_rule() {
    let mut template_test = TemplateTest::my_crate();
    let meme_coin_result = create_meme_coin(&mut template_test);
    let (holder_account, holder_proof, holder_secret) = template_test.create_funded_account();
    let (recipient_account, _, _) = template_test.create_empty_account();

    // Transfer coins to a holder and fetch the resource address.
    template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(meme_coin_result.meme_coin_component, "withdraw", args![50u64])
            .put_last_instruction_output_on_workspace("coins")
            .call_method(holder_account, "deposit", args![Workspace("coins")])
            .call_method(
                meme_coin_result.meme_coin_component,
                "vault_address",
                args![],
            )
            .build_and_seal(&meme_coin_result.admin_account_secret),
        vec![meme_coin_result.admin_account_proof.clone()],
    );
    let coin_resource = template_test.expect_return::<ResourceAddress>(3);

    // Owner updates resource rules (including freezing/disabling resource withdrawals).
    template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(
                meme_coin_result.meme_coin_component,
                "update_access_rule",
                args![ResourceAuthAction::Burn, AccessRule::AllowAll],
            )
            .call_method(
                meme_coin_result.meme_coin_component,
                "update_access_rule",
                args![ResourceAuthAction::Withdraw, AccessRule::DenyAll],
            )
            .build_and_seal(&meme_coin_result.admin_account_secret),
        vec![meme_coin_result.admin_account_proof.clone()],
    );

    // Non-owner holder can no longer withdraw tokens while Withdraw is DenyAll.
    let reject = template_test.execute_expect_failure(
        template_test
            .transaction()
            .call_method(holder_account, "withdraw", args![coin_resource, 20u64])
            .put_last_instruction_output_on_workspace("coins")
            .call_method(recipient_account, "deposit", args![Workspace("coins")])
            .build_and_seal(&holder_secret),
        vec![holder_proof.clone()],
    );
    assert_reject_reason(reject, "Access Denied");

    // Owner re-enables resource withdrawals, allowing the holder to transfer tokens again.
    template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(
                meme_coin_result.meme_coin_component,
                "update_access_rule",
                args![ResourceAuthAction::Withdraw, AccessRule::AllowAll],
            )
            .build_and_seal(&meme_coin_result.admin_account_secret),
        vec![meme_coin_result.admin_account_proof],
    );

    template_test.execute_expect_success(
        template_test
            .transaction()
            .call_method(holder_account, "withdraw", args![coin_resource, 20u64])
            .put_last_instruction_output_on_workspace("coins")
            .call_method(recipient_account, "deposit", args![Workspace("coins")])
            .call_method(recipient_account, "balance", args![coin_resource])
            .build_and_seal(&holder_secret),
        vec![holder_proof],
    );
    let recipient_balance = template_test.expect_return::<Amount>(3);
    assert_eq!(recipient_balance, 20u64);
}
