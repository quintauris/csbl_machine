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
pub mod thread_group;
pub mod value;

use indexing::Indexing;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

use crate::loader;

pub type Identifier = String;

pub type Vendor = HashMap<String, serde_json::Value>;

pub type Selector = PathBuf;

pub trait Resolve {
    fn resolve(
        &mut self,
        _: &Option<PathBuf>,
        _: &PathBuf,
        _: &mut HashSet<PathBuf>,
    ) -> loader::Result<()> {
        Ok(())
    }
}

pub enum AddressableScope {
    ThreadGroupArchitecture,
    ThreadGroupMemoryMap,
    Peripheral,
}

#[derive(Default)]
pub struct VisitCursor<'a> {
    thread_group: Option<(&'a String, &'a thread_group::ThreadGroup)>,
    peripheral: Option<(&'a String, &'a peripheral::Peripheral, Vec<i64>)>,
    addressables_scope: Option<AddressableScope>,
    addressables: Vec<(&'a String, &'a addressable::Addressable, Vec<i64>)>,
    register: Option<(&'a String, &'a register::Register, Vec<i64>)>,
    field: Option<(&'a String, &'a field::Field)>,
}

impl VisitCursor<'_> {
    pub fn selector(&self) -> Selector {
        let mut result = PathBuf::from("/");

        if let Some((name, _)) = &self.thread_group {
            result.push("thread_groups");
            result.push(name);
        }

        if let Some(scope) = &self.addressables_scope {
            match scope {
                AddressableScope::ThreadGroupArchitecture => {
                    result.push("architecture");
                    result.push("addressables");
                }
                AddressableScope::ThreadGroupMemoryMap => {
                    result.push("memory_map");
                }
                _ => (),
            }
        }

        if let Some((name, _, indexes)) = &self.peripheral {
            result.push("peripherals");
            result.push(name);

            if !indexes.is_empty() {
                result.push(
                    indexes
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<String>>()
                        .join("/"),
                );
            }

            if !self.addressables.is_empty() {
                result.push("addressables");
            }
        }

        let mut count = self.addressables.len();
        for (name, _, indexes) in &self.addressables {
            result.push(name);

            if !indexes.is_empty() {
                result.push(
                    indexes
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<String>>()
                        .join("/"),
                );
            }

            count -= 1;

            if count > 0 {
                result.push("children");
            }
        }

        if let Some((name, _, indexes)) = &self.register {
            result.push("registers");
            result.push(name);

            if !indexes.is_empty() {
                result.push(
                    indexes
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<String>>()
                        .join("/"),
                );
            }
        }

        if let Some((name, _)) = self.field {
            result.push("fields");
            result.push(name);
        }

        result
    }
}

pub trait Visitor {
    fn thread_group(&self, _: &VisitCursor) -> bool {
        true
    }

    fn peripheral(&self, _: &VisitCursor) -> bool {
        true
    }

    fn addressable(&self, _: &VisitCursor) -> bool {
        true
    }

    fn register(&self, _: &VisitCursor) -> bool {
        true
    }

    fn field(&self, _: &VisitCursor) -> bool {
        true
    }
}

pub trait Visit<'a> {
    fn visit_with_cursor(&'a self, visitor: &dyn Visitor, cursor: &mut VisitCursor<'a>) -> bool;
}

pub trait Override {
    fn override_attributes(
        &mut self,
        base: &Option<String>,
        offset: &Option<String>,
        indexing: &Option<Indexing>,
        position: &Option<i64>,
        thread_count: &Option<i64>,
    );
}

#[cfg(test)]
mod tests {
    use once_cell::sync::Lazy;
    use std::collections::HashMap;

    use crate::model::thread_group::{
        ThreadGroupArchitecture, ThreadGroupEndianness, ThreadGroupInstructionSet,
    };

    use super::Identifier;
    use super::addressable::{Addressable, AddressableDefaults, AddressableRegisterDefaults};
    use super::field::Field;
    use super::peripheral::Peripheral;
    use super::register::{Register, RegisterAccessPolicy, RegisterClass};
    use super::thread_group::ThreadGroup;

    pub(super) static MACHINE: Lazy<ThreadGroup> = Lazy::new(|| ThreadGroup {
        architecture: ThreadGroupArchitecture {
            instruction_set: ThreadGroupInstructionSet::RV32I,
            extensions: vec![],
            endianness: ThreadGroupEndianness::Little,
            addressables: HashMap::new(),
        },
        thread_count: Some(1),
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
        register_size: None,
        base: None,
        declarations: None,
        addressables: HashMap::new(),
        overlappings: None,
        parameters: None,
        vendor: None,
        indexing: None,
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
    pub(super) static REGISTER: Lazy<Register> = Lazy::new(|| Register {
        description: None,
        class: None,
        offset: None,
        width: None,
        declarations: None,
        fields: HashMap::new(),
        overlappings: None,
        access_policy: None,
        indexing: None,
        vendor: None,
    });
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
