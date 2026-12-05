use ootle_rs::provider::WantInput;
use std::collections::HashSet;
use tari_ootle_common_types::engine_types::substate::SubstateId;
use tari_template_lib_types::{ComponentAddress, ResourceAddress};

#[derive(Debug, Clone, Default)]
pub struct WantList {
    items: HashSet<WantInput>,
}

impl WantList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_vault_for_resource(
        mut self,
        component_address: ComponentAddress,
        resource_address: ResourceAddress,
        required: bool,
    ) -> Self {
        let required_entry = WantInput::VaultForResource {
            component_address,
            resource_address,
            required: true,
        };
        if self.items.contains(&required_entry) {
            return self;
        }
        if required {
            self.items.remove(&WantInput::VaultForResource {
                component_address,
                resource_address,
                required: false,
            });
            self.items.insert(required_entry);
        } else {
            self.items.insert(WantInput::VaultForResource {
                component_address,
                resource_address,
                required: false,
            });
        }
        self
    }

    pub fn add_specific_substate<T: Into<SubstateId>>(
        mut self,
        substate_id: T,
        required: bool,
    ) -> Self {
        let substate_id = substate_id.into();
        let required_entry = WantInput::SpecificSubstate {
            substate_id: substate_id.clone(),
            required: true,
        };
        if self.items.contains(&required_entry) {
            return self;
        }
        if required {
            self.items.remove(&WantInput::SpecificSubstate {
                substate_id: substate_id.clone(),
                required: false,
            });
            self.items.insert(required_entry);
        } else {
            self.items.insert(WantInput::SpecificSubstate {
                substate_id,
                required: false,
            });
        }
        self
    }

    pub fn items(&self) -> &HashSet<WantInput> {
        &self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tari_template_lib_types::{ObjectKey, constants::TARI_TOKEN};

    #[test]
    fn coalesces_duplicate_vault_and_substate_entries_preserving_required() {
        let comp_a = ComponentAddress::new(ObjectKey::from_array([1u8; ObjectKey::LENGTH]));
        let comp_b = ComponentAddress::new(ObjectKey::from_array([2u8; ObjectKey::LENGTH]));

        // Upgrading optional -> required and then re-adding optional must leave a single `required: true` item.
        let list = WantList::new()
            .add_vault_for_resource(comp_a, TARI_TOKEN, false)
            .add_vault_for_resource(comp_a, TARI_TOKEN, true)
            .add_vault_for_resource(comp_a, TARI_TOKEN, false)
            .add_vault_for_resource(comp_b, TARI_TOKEN, false)
            .add_specific_substate(TARI_TOKEN, false)
            .add_specific_substate(TARI_TOKEN, true)
            .add_specific_substate(TARI_TOKEN, false);

        assert_eq!(list.items().len(), 3);
        assert!(list.items().contains(&WantInput::VaultForResource {
            component_address: comp_a,
            resource_address: TARI_TOKEN,
            required: true,
        }));
        assert!(list.items().contains(&WantInput::VaultForResource {
            component_address: comp_b,
            resource_address: TARI_TOKEN,
            required: false,
        }));
        assert!(list.items().contains(&WantInput::SpecificSubstate {
            substate_id: SubstateId::Resource(TARI_TOKEN),
            required: true,
        }));
    }
}
