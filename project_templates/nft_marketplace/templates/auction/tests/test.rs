use tari_engine_types::virtual_substate::{VirtualSubstate, VirtualSubstateId};
use tari_ootle_common_types::substate_type::SubstateType;
use tari_template_lib::{
    models::Bucket,
    types::{
        Amount, ComponentAddress, Metadata, NonFungibleAddress, ResourceAddress, amount,
        constants::{NFT_FAUCET_COMPONENT_ADDRESS, TARI_TOKEN},
    },
};
use tari_template_test_tooling::{
    TemplateTest, crypto::RistrettoSecretKey, support::assert_error::assert_reject_reason,
    transaction::args,
};

#[test]
fn auction_period_ends_with_winning_bid() {
    let TestSetup {
        mut test,
        auction_index_component,
        seller,
        seller_nft_address,
    } = setup();

    // create an auction for the NFT
    let auction = AuctionRequest {
        marketplace: auction_index_component,
        seller: seller.clone(),
        nft: seller_nft_address.clone(),
        min_price: None,
        buy_price: None,
        epoch_period: 10,
    };
    let (auction_component, _) = create_auction(&mut test, &auction);

    // store the seller account balance for later checks
    let seller_balance = get_account_tari_balance(&mut test, &seller);

    // place a bid
    let bidder1 = create_account(&mut test);
    let bid1 = BidRequest {
        auction: auction_component,
        bidder: bidder1.clone(),
        bid: amount![100],
    };
    bid(&mut test, &bid1);
    let bidder1_balance = get_account_tari_balance(&mut test, &bidder1);

    // place a higher bid
    let bidder2 = create_account(&mut test);
    let bid2 = BidRequest {
        auction: auction_component,
        bidder: bidder2.clone(),
        bid: amount![200],
    };
    bid(&mut test, &bid2);

    // bidder2 is now the highest bidder, so the previous bid must have been refunded to bidder1
    let bidder1_balance_after_refund = get_account_tari_balance(&mut test, &bidder1);
    assert_eq!(bidder1_balance_after_refund, bidder1_balance + bid1.bid);

    // advance the epoch so the auction period expires
    set_epoch(&mut test, auction.epoch_period + 1);

    // the winning bidder (bidder2) withdraws the NFT
    let finish = FinishRequest {
        auction: auction_component,
        account: bidder2.clone(),
    };
    finish_auction(&mut test, &finish);

    // the seller received the bid payment
    let seller_balance_after_sell = get_account_tari_balance(&mut test, &seller);
    assert_eq!(seller_balance_after_sell, seller_balance + bid2.bid);
}

#[test]
fn auction_period_ends_with_no_winning_bid() {
    let TestSetup {
        mut test,
        auction_index_component,
        seller,
        seller_nft_address,
    } = setup();

    // create an auction for the NFT
    let auction = AuctionRequest {
        marketplace: auction_index_component,
        seller: seller.clone(),
        nft: seller_nft_address.clone(),
        min_price: None,
        buy_price: None,
        epoch_period: 10,
    };
    let (auction_component, _) = create_auction(&mut test, &auction);

    // the NFT is no longer in the seller's account
    let seller_nft_balance =
        get_account_balance(&mut test, &seller, seller_nft_address.resource_address());
    assert_eq!(seller_nft_balance, 0);

    // advance the epoch so the auction period expires
    set_epoch(&mut test, auction.epoch_period + 1);

    // the seller withdraws the NFT
    let finish = FinishRequest {
        auction: auction_component,
        account: seller.clone(),
    };
    finish_auction(&mut test, &finish);

    // the nft has been deposited into the seller again
    let seller_nft_balance =
        get_account_balance(&mut test, &seller, seller_nft_address.resource_address());
    assert_eq!(seller_nft_balance, 1);
}

#[test]
fn auction_finishes_by_buying_price_bid() {
    let TestSetup {
        mut test,
        auction_index_component,
        seller,
        seller_nft_address,
    } = setup();

    // create an auction for the NFT
    let buy_price = amount![100];
    let auction = AuctionRequest {
        marketplace: auction_index_component,
        seller: seller.clone(),
        nft: seller_nft_address.clone(),
        min_price: None,
        buy_price: Some(buy_price),
        epoch_period: 10,
    };
    let (auction_component, _) = create_auction(&mut test, &auction);

    // store the seller account balance for later checks
    let seller_balance = get_account_tari_balance(&mut test, &seller);

    // place a bid that matches the buying price of the NFT
    let bidder1 = create_account(&mut test);
    let bid1 = BidRequest {
        auction: auction_component,
        bidder: bidder1.clone(),
        bid: buy_price,
    };
    bid(&mut test, &bid1);

    // Notice that we DON'T advance the epoch period
    // so the Auction has not expired

    // the bidder received the NFT, because he paid the buy price

    // the seller received the bid payment
    let seller_balance_after_sell = get_account_tari_balance(&mut test, &seller);
    assert_eq!(seller_balance_after_sell, seller_balance + buy_price);
}

#[test]
fn auction_cancelled_by_seller() {
    let TestSetup {
        mut test,
        auction_index_component,
        seller,
        seller_nft_address,
    } = setup();

    // create an auction for the NFT
    let auction = AuctionRequest {
        marketplace: auction_index_component,
        seller: seller.clone(),
        nft: seller_nft_address.clone(),
        min_price: None,
        buy_price: None,
        epoch_period: 10,
    };
    let (auction_component, seller_badge) = create_auction(&mut test, &auction);

    // place a bid
    let bidder1 = create_account(&mut test);
    let bid1 = BidRequest {
        auction: auction_component,
        bidder: bidder1.clone(),
        bid: amount![100],
    };
    bid(&mut test, &bid1);
    let bidder1_balance = get_account_tari_balance(&mut test, &bidder1);

    // Notice that we DON'T advance the epoch period
    // so the Auction has not expired

    // the seller cancels the NFT
    let finish = CancelRequest {
        auction: auction_component,
        account: seller.clone(),
        seller_badge,
    };
    cancel_auction(&mut test, &finish);

    // the nft has been deposited into the seller again
    let seller_nft_balance =
        get_account_balance(&mut test, &seller, seller_nft_address.resource_address());
    assert_eq!(seller_nft_balance, 1);

    // the existing bid has been refunded
    let bidder1_balance_after_cancel = get_account_tari_balance(&mut test, &bidder1);
    assert_eq!(bidder1_balance_after_cancel, bidder1_balance + bid1.bid);
}

#[test]
fn it_rejects_invalid_auctions() {
    let TestSetup {
        mut test,
        auction_index_component,
        seller,
        seller_nft_address,
    } = setup();

    // reject if resource is not an nft
    // we test it by trying to auction a Tari fungible token
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                seller.component,
                "withdraw",
                args![TARI_TOKEN, Amount::new(1)],
            ) // invalid resource
            .put_last_instruction_output_on_workspace("nft_bucket")
            .call_method(
                auction_index_component,
                "create_auction",
                args![
                    Workspace("nft_bucket"),
                    seller.component,
                    None::<Amount>,
                    None::<Amount>,
                    10
                ],
            )
            .put_last_instruction_output_on_workspace("seller_badge")
            .call_method(
                seller.component,
                "deposit",
                args![Workspace("seller_badge")],
            )
            .build_and_seal(&seller.key),
        vec![seller.owner_token.clone()],
    );
    assert_reject_reason(reason, "The resource is not a NFT");

    // reject if multiple nfts in the bucket
    mint_account_nft(&mut test, &seller);
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                seller.component,
                "withdraw",
                args![*seller_nft_address.resource_address(), Amount::new(2)],
            ) // invalid bucket
            .put_last_instruction_output_on_workspace("nft_bucket")
            .call_method(
                auction_index_component,
                "create_auction",
                args![
                    Workspace("nft_bucket"),
                    seller.component,
                    None::<Amount>,
                    None::<Amount>,
                    10
                ],
            )
            .put_last_instruction_output_on_workspace("seller_badge")
            .call_method(
                seller.component,
                "deposit",
                args![Workspace("seller_badge")],
            )
            .build_and_seal(&seller.key),
        vec![seller.owner_token.clone()],
    );
    assert_reject_reason(reason, "Can only start an auction of a single NFT");

    // reject if the auction period is invalid
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                seller.component,
                "withdraw",
                args![*seller_nft_address.resource_address(), Amount::new(1)],
            )
            .put_last_instruction_output_on_workspace("nft_bucket")
            .call_method(
                auction_index_component,
                "create_auction",
                args![
                    Workspace("nft_bucket"),
                    seller.component,
                    None::<Amount>,
                    None::<Amount>,
                    0
                ],
            ) // invalid period
            .put_last_instruction_output_on_workspace("seller_badge")
            .call_method(
                seller.component,
                "deposit",
                args![Workspace("seller_badge")],
            )
            .build_and_seal(&seller.key),
        vec![seller.owner_token.clone()],
    );
    assert_reject_reason(reason, "Invalid auction period");

    // reject if the seller account is not an account component
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                seller.component,
                "withdraw",
                args![*seller_nft_address.resource_address(), Amount::new(1)],
            )
            .put_last_instruction_output_on_workspace("nft_bucket")
            .call_method(
                auction_index_component,
                "create_auction",
                args![
                    Workspace("nft_bucket"),
                    NFT_FAUCET_COMPONENT_ADDRESS, // invalid component, it's not an account
                    None::<Amount>,
                    None::<Amount>,
                    10
                ],
            )
            .put_last_instruction_output_on_workspace("seller_badge")
            .call_method(
                seller.component,
                "deposit",
                args![Workspace("seller_badge")],
            )
            .build_and_seal(&seller.key),
        vec![seller.owner_token],
    );
    assert_reject_reason(reason, "Invalid bidder account");
}

#[test]
fn it_rejects_invalid_bids() {
    let TestSetup {
        mut test,
        auction_index_component,
        seller,
        seller_nft_address,
    } = setup();

    // let's publish a valid auction for the rest of the asserts
    let min_price = Amount::new(100);
    let buy_price = Amount::new(500);
    let auction_period = 10;
    let auction = AuctionRequest {
        marketplace: auction_index_component,
        seller,
        nft: seller_nft_address,
        min_price: Some(min_price),
        buy_price: Some(buy_price),
        epoch_period: auction_period,
    };
    let (auction_component, _) = create_auction(&mut test, &auction);

    // reject if the payment is not in Tari
    let bidder = create_account(&mut test);
    let bidder_nft_address = mint_account_nft(&mut test, &bidder);
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                bidder.component,
                "withdraw",
                args![*bidder_nft_address.resource_address(), Amount::new(1)],
            )
            .put_last_instruction_output_on_workspace("payment")
            .call_method(
                auction_component,
                "bid",
                args![bidder.component, Workspace("payment")],
            )
            .build_and_seal(&bidder.key),
        vec![bidder.owner_token.clone()],
    );
    assert_reject_reason(
        reason,
        "Invalid payment resource, the marketplace only accepts Tari tokens",
    );

    // reject if bid price is too low
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                bidder.component,
                "withdraw",
                args![TARI_TOKEN, min_price - 1],
            )
            .put_last_instruction_output_on_workspace("payment")
            .call_method(
                auction_component,
                "bid",
                args![bidder.component, Workspace("payment")],
            )
            .build_and_seal(&bidder.key),
        vec![bidder.owner_token.clone()],
    );
    assert_reject_reason(reason, "Minimum price not met");

    // reject if bid price is too high (higher than the buy price)
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                bidder.component,
                "withdraw",
                args![TARI_TOKEN, buy_price + 1],
            )
            .put_last_instruction_output_on_workspace("payment")
            .call_method(
                auction_component,
                "bid",
                args![bidder.component, Workspace("payment")],
            )
            .build_and_seal(&bidder.key),
        vec![bidder.owner_token.clone()],
    );
    assert_reject_reason(reason, "Payment exceeds the buying price");

    // reject if the bidder account is not an account component
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                bidder.component,
                "withdraw",
                args![TARI_TOKEN, Amount::new(1)],
            )
            .put_last_instruction_output_on_workspace("payment")
            // using a non-account component address instead of the bidder's account
            .call_method(
                auction_component,
                "bid",
                args![NFT_FAUCET_COMPONENT_ADDRESS, Workspace("payment")],
            )
            .build_and_seal(&bidder.key),
        vec![bidder.owner_token.clone()],
    );
    assert_reject_reason(reason, "Invalid bidder account");

    // reject if the auction has expired
    set_epoch(&mut test, auction_period + 1);
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                bidder.component,
                "withdraw",
                args![TARI_TOKEN, min_price + 1],
            )
            .put_last_instruction_output_on_workspace("payment")
            .call_method(
                auction_component,
                "bid",
                args![bidder.component, Workspace("payment")],
            )
            .build_and_seal(&bidder.key),
        vec![bidder.owner_token],
    );
    assert_reject_reason(reason, "Auction has expired");
}

#[test]
fn it_rejects_invalid_auction_finish() {
    let TestSetup {
        mut test,
        auction_index_component,
        seller,
        seller_nft_address,
    } = setup();
    // let's publish a valid auction
    let min_price = amount![100];
    let buy_price = amount![500];
    let auction_period = 10;
    let auction = AuctionRequest {
        marketplace: auction_index_component,
        seller,
        nft: seller_nft_address,
        min_price: Some(min_price),
        buy_price: Some(buy_price),
        epoch_period: auction_period,
    };
    let (auction_component, _) = create_auction(&mut test, &auction);

    // let's make a bidder place a leading bid
    let bidder = create_account(&mut test);
    let bid_req = BidRequest {
        auction: auction_component,
        bidder: bidder.clone(),
        bid: min_price + 1,
    };
    bid(&mut test, &bid_req);

    // the auction period has not ended yet, so the bidder should not be able to finish
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(auction_component, "finish", args![])
            .build_and_seal(&bidder.key),
        vec![bidder.owner_token],
    );
    assert_reject_reason(reason, "Auction is still in progress");
}

#[test]
fn it_rejects_invalid_auction_cancels() {
    let TestSetup {
        mut test,
        auction_index_component,
        seller,
        seller_nft_address,
    } = setup();

    // create an auction for the NFT
    let auction_period = 10;
    let auction = AuctionRequest {
        marketplace: auction_index_component,
        seller: seller.clone(),
        nft: seller_nft_address,
        min_price: None,
        buy_price: None,
        epoch_period: auction_period,
    };
    let (auction_component, badge) = create_auction(&mut test, &auction);

    // the badge has not been emitted by the marketplace
    let other_nft = mint_account_nft(&mut test, &seller);

    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                seller.component,
                "withdraw_non_fungible",
                args![*other_nft.resource_address(), other_nft.id().clone()],
            )
            .put_last_instruction_output_on_workspace("invalid_badge")
            .call_method(
                auction_component,
                "cancel",
                args![Workspace("invalid_badge")],
            )
            .build_and_seal(&seller.key),
        vec![seller.owner_token.clone()],
    );
    assert_reject_reason(reason, "Invalid seller badge");

    // reject the cancel if the auction has ended
    set_epoch(&mut test, auction_period + 1);
    let reason = test.execute_expect_failure(
        test.transaction()
            .call_method(
                seller.component,
                "withdraw_non_fungible",
                args![*badge.resource_address(), badge.id().clone()],
            )
            .put_last_instruction_output_on_workspace("badge")
            .call_method(auction_component, "cancel", args![Workspace("badge")])
            .build_and_seal(&seller.key),
        vec![seller.owner_token],
    );
    assert_reject_reason(reason, "Auction has ended");
}

#[derive(Clone, Debug)]
struct Account {
    pub component: ComponentAddress,
    pub owner_token: NonFungibleAddress,
    pub key: RistrettoSecretKey,
}

struct TestSetup {
    test: TemplateTest,
    auction_index_component: ComponentAddress,
    seller: Account,
    seller_nft_address: NonFungibleAddress,
}

fn setup() -> TestSetup {
    let mut test = TemplateTest::new(".", [".", "../index"]);
    let auction_index_template = test.get_template_address("AuctionIndex");
    let auction_template = test.get_template_address("Auction");

    // create the seller account
    let (seller_account, seller_owner_token, seller_key) = test.create_funded_account();
    let seller = Account {
        component: seller_account,
        owner_token: seller_owner_token,
        key: seller_key,
    };

    // create the auction index component
    test.execute_expect_success(
        test.transaction()
            .call_function(auction_index_template, "new", args![auction_template])
            .build_and_seal(&seller.key),
        vec![seller.owner_token.clone()],
    );
    let auction_index_component = test.expect_return::<ComponentAddress>(0);

    // mint an NFT that the seller is going to put on sale
    let seller_nft_address = mint_account_nft(&mut test, &seller);

    TestSetup {
        test,
        auction_index_component,
        seller,
        seller_nft_address,
    }
}

fn create_account(test: &mut TemplateTest) -> Account {
    let (component, owner_token, key) = test.create_funded_account();
    Account {
        component,
        owner_token,
        key,
    }
}

fn get_account_balance(
    test: &mut TemplateTest,
    account: &Account,
    resource: &ResourceAddress,
) -> Amount {
    test.execute_expect_success(
        test.transaction()
            .call_method(account.component, "balance", args![*resource])
            .build_and_seal(&account.key),
        vec![account.owner_token.clone()],
    );
    test.expect_return::<Amount>(0)
}

fn get_account_tari_balance(test: &mut TemplateTest, account: &Account) -> Amount {
    get_account_balance(test, account, &TARI_TOKEN)
}

fn mint_account_nft(test: &mut TemplateTest, account: &Account) -> NonFungibleAddress {
    let mut nft_metadata = Metadata::new();
    nft_metadata.insert("name", "my_custom_nft");

    test.execute_expect_success(
        test.transaction()
            .call_method(NFT_FAUCET_COMPONENT_ADDRESS, "mint", args![1, nft_metadata])
            .put_last_instruction_output_on_workspace("nft_bucket")
            .call_method(account.component, "deposit", args![Workspace("nft_bucket")])
            .build_and_seal(&account.key),
        vec![account.owner_token.clone()],
    );
    let output = test.get_previous_output_address(SubstateType::NonFungible);
    output.as_non_fungible_address().unwrap().clone()
}

#[derive(Clone, Debug)]
struct AuctionRequest {
    marketplace: ComponentAddress,
    seller: Account,
    nft: NonFungibleAddress,
    min_price: Option<Amount>,
    buy_price: Option<Amount>,
    epoch_period: u64,
}

// returns the seller badge
fn create_auction(
    test: &mut TemplateTest,
    req: &AuctionRequest,
) -> (ComponentAddress, NonFungibleAddress) {
    test.execute_expect_success(
        test.transaction()
            .call_method(
                req.seller.component,
                "withdraw",
                args![*req.nft.resource_address(), Amount::new(1)],
            )
            .put_last_instruction_output_on_workspace("nft_bucket")
            .call_method(
                req.marketplace,
                "create_auction",
                args![
                    Workspace("nft_bucket"),
                    req.seller.component,
                    req.min_price,
                    req.buy_price,
                    req.epoch_period
                ],
            )
            .put_last_instruction_output_on_workspace("ret")
            .call_method(req.seller.component, "deposit", args![Workspace("ret.1")])
            .build_and_seal(&req.seller.key),
        vec![req.seller.owner_token.clone()],
    );

    let (auction_component, _) = test.expect_return::<(ComponentAddress, Bucket)>(2);

    let output = test.get_previous_output_address(SubstateType::NonFungible);
    let seller_badge = output.as_non_fungible_address().unwrap().clone();

    (auction_component, seller_badge)
}

#[derive(Clone, Debug)]
struct BidRequest {
    auction: ComponentAddress,
    bidder: Account,
    bid: Amount,
}

fn bid(test: &mut TemplateTest, req: &BidRequest) {
    test.execute_expect_success(
        test.transaction()
            .call_method(req.bidder.component, "withdraw", args![TARI_TOKEN, req.bid])
            .put_last_instruction_output_on_workspace("payment")
            .call_method(
                req.auction,
                "bid",
                args![req.bidder.component, Workspace("payment")],
            )
            .build_and_seal(&req.bidder.key),
        vec![req.bidder.owner_token.clone()],
    );
}

fn set_epoch(test: &mut TemplateTest, new_epoch: u64) {
    test.set_virtual_substate(
        VirtualSubstateId::CurrentEpoch,
        VirtualSubstate::CurrentEpoch(new_epoch),
    );
}

#[derive(Clone, Debug)]
struct FinishRequest {
    auction: ComponentAddress,
    account: Account,
}

fn finish_auction(test: &mut TemplateTest, req: &FinishRequest) {
    test.execute_expect_success(
        test.transaction()
            .call_method(req.auction, "finish", args![])
            .build_and_seal(&req.account.key),
        vec![req.account.owner_token.clone()],
    );
}

#[derive(Clone, Debug)]
struct CancelRequest {
    auction: ComponentAddress,
    account: Account,
    seller_badge: NonFungibleAddress,
}

fn cancel_auction(test: &mut TemplateTest, req: &CancelRequest) {
    test.execute_expect_success(
        test.transaction()
            .call_method(
                req.account.component,
                "withdraw_non_fungible",
                args![
                    *req.seller_badge.resource_address(),
                    req.seller_badge.id().clone()
                ],
            )
            .put_last_instruction_output_on_workspace("seller_badge")
            .call_method(req.auction, "cancel", args![Workspace("seller_badge")])
            .build_and_seal(&req.account.key),
        vec![req.account.owner_token.clone()],
    );
}
