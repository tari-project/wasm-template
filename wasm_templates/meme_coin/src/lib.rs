use tari_template_lib::prelude::*;

#[template]
pub mod {{ project-name | snake_case }} {
    use super::*;

    pub struct {{ project-name | upper_camel_case }} {
        token_vault: Vault,
    }

    impl {{ project-name | upper_camel_case }} {
        pub fn create(
            initial_supply: Amount,
            token_symbol: String,
            token_image_url: Option<String>,
            metadata: Metadata,
        ) -> Component<Self> {
            // initial coin with supply
            let mut coins = ResourceBuilder::public_fungible()
                .with_token_symbol(&token_symbol)
                .with_metadata(metadata)
                .with_owner_rule(OwnerRule::OwnedBySigner)
                .mintable(rule!(deny_all), OWNER)
                .burnable(rule!(deny_all), OWNER)
                .recallable(rule!(deny_all), OWNER)
                .freezable(rule!(deny_all), OWNER)
                .withdrawable(rule!(allow_all), OWNER)
                .depositable(rule!(allow_all), OWNER);
            if let Some(url) = token_image_url {
                coins = coins.with_image_url(url);
            }
            let coins = coins.initial_supply(initial_supply);

            let access_rules = AccessRules::new()
                .add_method_rule("vault_address", rule!(allow_all))
                .add_method_rule("total_supply", rule!(allow_all))
                .add_method_rule("balance", rule!(allow_all))
                .default(rule!(deny_all));

            Component::new(Self {
                token_vault: Vault::from_bucket(coins),
            })
                // This is the default OwnerRule so could be omitted
                .with_owner_rule(OwnerRule::OwnedBySigner)
                .with_access_rules(access_rules)
                .create()
        }

        pub fn update_access_rule(&mut self, action: ResourceAuthAction, new_rule: AccessRule) {
            self.token_vault
                .get_resource_manager()
                .update_access_rule(action, new_rule)
        }

        pub fn burn(&mut self, amount: Amount) {
            let bucket = self.token_vault.withdraw(amount);
            bucket.burn();
        }

        pub fn withdraw(&mut self, amount: Amount) -> Bucket {
            self.token_vault.withdraw(amount)
        }

        pub fn mint(&mut self, amount: Amount) {
            let bucket =
                self.token_vault.get_resource_manager().mint_fungible(amount);
            self.token_vault.deposit(bucket);
        }

        pub fn vault_address(&self) -> ResourceAddress {
            self.token_vault.resource_address()
        }

        pub fn total_supply(&self) -> Amount {
            self.token_vault.get_resource_manager().total_supply()
        }

        pub fn balance(&self) -> Amount {
            self.token_vault.balance()
        }
    }
}
