// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

pub mod addressable;
pub mod declaration;
pub mod description;
pub mod field;
pub mod indexing;
pub mod instance;
pub mod machine;
pub mod overlappings;
pub mod parameter;
pub mod peripheral;
pub mod referenceable;
pub mod register;
pub mod reset;
pub mod value;

use indexing::Indexing;
use std::{collections::HashMap, path::PathBuf};

use crate::loader;

pub type Identifier = String;

pub type Vendor = HashMap<String, serde_json::Value>;

pub trait Resolve {
    fn resolve(&mut self, _: &PathBuf, _: &PathBuf) -> loader::Result<()> {
        Ok(())
    }
}

pub trait Override {
    fn override_attributes(
        &mut self,
        base: &Option<String>,
        offset: &Option<String>,
        indexing: &Option<Indexing>,
        position: &Option<i64>,
    );
}

#[cfg(test)]
mod tests {
    use once_cell::sync::Lazy;
    use std::collections::HashMap;

    use super::Identifier;
    use super::addressable::{Addressable, AddressableDefaults, AddressableRegisterDefaults};
    use super::field::Field;
    use super::machine::Machine;
    use super::peripheral::Peripheral;
    use super::register::{Register, RegisterAccessPolicy, RegisterClass};

    pub(super) static MACHINE: Lazy<Machine> = Lazy::new(|| Machine {
        name: Identifier::new(),
        meta_model_version: String::new(),
        description: None,
        word_size: 128,
        max_transfer_size: None,
        declarations: None,
        memory_map: HashMap::new(),
        peripherals: HashMap::new(),
        overlappings: None,
        reset_types: None,
        mappings: None,
        parameters: HashMap::new(),
        vendor: None,
        license: None,
    });
    pub(super) static PERIPHERAL: Lazy<Peripheral> = Lazy::new(|| Peripheral {
        name: Identifier::new(),
        description: None,
        instance: Some(Identifier::new()),
        word_size: None,
        base: None,
        declarations: None,
        addressables: HashMap::new(),
        overlappings: None,
        parameters: None,
        vendor: None,
        indexing: None,
        architecture: None,
        license: None,
    });
    pub(super) static ADDRESSABLE: Addressable = Addressable {
        description: None,
        offset: None,
        size: String::new(),
        declarations: None,
        registers: None,
        overlappings: None,
        read: None,
        write: None,
        execute: None,
        attributes: None,
        vendor: None,
        indexing: None,
        default: AddressableDefaults {
            register: AddressableRegisterDefaults {
                class: RegisterClass::MemoryMapped,
                width: None,
                hw_volatile: Some(false),
                access_policy: Some(RegisterAccessPolicy::ReadOnly),
            },
        },
        children: None,
        license: None,
    };
    pub(super) static REGISTER: Register = Register {
        description: None,
        class: None,
        offset: None,
        width: None,
        hw_volatile: None,
        declarations: None,
        values: None,
        fields: None,
        overlappings: None,
        access_policy: None,
        on_reset: None,
        indexing: None,
        vendor: None,
    };
    pub(super) static FIELD: Field = Field {
        description: None,
        position: Some(0),
        length: None,
        hw_volatile: None,
        values: None,
        read_values: None,
        write_values: None,
        ranges: None,
        on_read: None,
        on_write: None,
        on_reset: None,
        read_policy: None,
        write_policy: None,
        vendor: None,
    };
}
