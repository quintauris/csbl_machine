// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use super::Identifier;
use super::Resolve;
use super::Vendor;
use super::addressable::Addressable;
use super::declaration::Declaration;
use super::description::{Described, Description};
use super::instance::InstancePeripheral;
use super::overlappings::Overlappings;
use super::parameter::Parameter;
use super::peripheral::Peripheral;
use super::referenceable::Referenceable;
use super::reset::{ResetAction, ResetType};
use crate::model::VisitCursor;
use crate::model::{Override, indexing::Indexing};
use crate::{loader, model::instance::InstanceAddressable};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ThreadGroupMappings {
    pub reset_values: Option<HashMap<Identifier, HashMap<Identifier, ResetAction>>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ThreadGroupEndianness {
    #[serde(rename = "little")]
    Little,
    #[serde(rename = "big")]
    Big,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ThreadGroupInstructionSet {
    RV32I,
    RV32E,
    RV64E,
    RV64I,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ThreadGroupArchitecture {
    pub instruction_set: ThreadGroupInstructionSet,
    pub extensions: Vec<Identifier>,
    pub endianness: ThreadGroupEndianness,
    pub addressables: HashMap<Identifier, Referenceable<Addressable>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ThreadGroup {
    pub architecture: ThreadGroupArchitecture,
    pub word_size: u32,
    pub thread_count: Option<i64>,
    pub description: Option<Description>,
    pub max_transfer_size: Option<u32>,
    pub declarations: Option<HashMap<Identifier, Declaration>>,
    pub memory_map: HashMap<Identifier, Referenceable<Addressable>>,
    pub peripherals: HashMap<Identifier, Referenceable<Peripheral>>,
    pub overlappings: Option<Overlappings>,
    pub reset_types: Option<HashMap<Identifier, ResetType>>,
    pub mappings: Option<ThreadGroupMappings>,
    pub parameters: HashMap<Identifier, Parameter>,
    pub vendor: Option<Vendor>,
    pub license: Option<String>,
}

impl Described for ThreadGroup {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Override for ThreadGroup {
    fn override_attributes(
        &mut self,
        _: &Option<String>,
        _: &Option<String>,
        _: &Option<Indexing>,
        _: &Option<i64>,
        thread_count: &Option<i64>,
    ) {
        if let Some(b) = thread_count {
            self.thread_count = Some(*b);
        }
    }
}

impl Resolve for ThreadGroup {
    fn resolve(
        &mut self,
        meta_model_search_path: &Option<PathBuf>,
        include_search_path: &PathBuf,
        dependencies: &mut HashSet<PathBuf>,
    ) -> loader::Result<()> {
        for (key, reference) in &mut self
            .memory_map
            .iter_mut()
            .chain(self.architecture.addressables.iter_mut())
        {
            let reference_addressable = match reference {
                Referenceable::Reference(r) => r.addressable.clone(),
                Referenceable::Inplace(i) => Some(InstanceAddressable {
                    offset: i.offset.clone(),
                    indexing: i.indexing.clone(),
                }),
            };

            match reference_addressable {
                Some(parameters) => {
                    reference.resolve(
                        &self.declarations,
                        meta_model_search_path,
                        include_search_path,
                        dependencies,
                    )?;

                    let addressable = reference.dereference_mut();

                    addressable.offset = parameters.offset.clone();
                    addressable.indexing = parameters.indexing.clone();
                    addressable.resolve(
                        meta_model_search_path,
                        include_search_path,
                        dependencies,
                    )?;
                }
                None => {
                    return Err(loader::Error::ValidationError(format!(
                        "Missing reference parameters in addressable instantiation '{key}'."
                    )));
                }
            }
        }

        for (key, reference) in &mut self.peripherals {
            let reference_peripheral = match reference {
                Referenceable::Reference(r) => r.peripheral.clone(),
                Referenceable::Inplace(i) => Some(InstancePeripheral {
                    base: i.base.clone(),
                    indexing: i.indexing.clone(),
                }),
            };

            match reference_peripheral {
                Some(parameters) => {
                    reference.resolve(
                        &self.declarations,
                        meta_model_search_path,
                        include_search_path,
                        dependencies,
                    )?;

                    let peripheral = reference.dereference_mut();

                    peripheral.instance = Some(key.clone());
                    peripheral.base = parameters.base.clone();
                    peripheral.indexing = parameters.indexing.clone();
                    peripheral.resolve(
                        meta_model_search_path,
                        include_search_path,
                        dependencies,
                    )?;
                }
                None => {
                    return Err(loader::Error::ValidationError(format!(
                        "Missing reference parameters peripheral instantiation '{key}'."
                    )));
                }
            }
        }

        Ok(())
    }
}

impl ThreadGroup {
    #[allow(unused)]
    pub fn resolve_max_transfer_size(&self) -> u32 {
        self.max_transfer_size.unwrap_or(self.word_size)
    }

    #[allow(unused)]
    pub fn resolve_thread_count(&self) -> i64 {
        self.thread_count.unwrap_or(1)
    }
}

impl<'a> super::Visit<'a> for ThreadGroup {
    fn visit_with_cursor(
        &'a self,
        visitor: &dyn super::Visitor,
        cursor: &mut VisitCursor<'a>,
    ) -> bool {
        let mut proceed = visitor.thread_group(cursor);

        if proceed {
            cursor.addressables_scope = Some(super::AddressableScope::ThreadGroupArchitecture);

            for (key, reference) in &self.architecture.addressables {
                let addressable = reference.dereference();

                if let Some(indexing) = &addressable.indexing {
                    for indexes in indexing.iter_valid_indexes() {
                        cursor.addressables.push((key, addressable, indexes));
                        proceed = addressable.visit_with_cursor(visitor, cursor);
                        if !proceed {
                            break;
                        }
                        cursor.addressables.pop();
                    }
                } else {
                    cursor.addressables.push((key, addressable, vec![]));
                    proceed = addressable.visit_with_cursor(visitor, cursor);
                    if !proceed {
                        break;
                    }
                    cursor.addressables.pop();
                }

                if !proceed {
                    break;
                }
            }
        }

        if proceed {
            cursor.addressables_scope = Some(super::AddressableScope::ThreadGroupMemoryMap);

            for (key, reference) in &self.memory_map {
                let addressable = reference.dereference();

                if let Some(indexing) = &addressable.indexing {
                    for indexes in indexing.iter_valid_indexes() {
                        cursor.addressables.push((key, addressable, indexes));
                        proceed = addressable.visit_with_cursor(visitor, cursor);
                        if !proceed {
                            break;
                        }
                        cursor.addressables.pop();
                    }
                } else {
                    cursor.addressables.push((key, addressable, vec![]));
                    proceed = addressable.visit_with_cursor(visitor, cursor);
                    if !proceed {
                        break;
                    }
                    cursor.addressables.pop();
                }

                if !proceed {
                    break;
                }
            }
        }

        if proceed {
            cursor.addressables.clear();
            cursor.addressables_scope = None;

            for (key, reference) in &self.peripherals {
                let peripheral = reference.dereference();

                if let Some(indexing) = &peripheral.indexing {
                    for indexes in indexing.iter_valid_indexes() {
                        cursor.peripheral = Some((key, peripheral, indexes));
                        proceed = peripheral.visit_with_cursor(visitor, cursor);
                        if !proceed {
                            break;
                        }
                    }
                } else {
                    cursor.peripheral = Some((key, peripheral, vec![]));
                    proceed = peripheral.visit_with_cursor(visitor, cursor);
                }

                if !proceed {
                    break;
                }
            }
        }

        if proceed {
            cursor.peripheral = None;
            cursor.addressables_scope = None;
            cursor.addressables.clear();
        }

        proceed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use once_cell::sync::Lazy;
    use std::{assert_eq, vec};

    static MACHINE: Lazy<ThreadGroup> = Lazy::new(|| ThreadGroup {
        architecture: ThreadGroupArchitecture {
            instruction_set: ThreadGroupInstructionSet::RV32I,
            extensions: vec![],
            endianness: ThreadGroupEndianness::Little,
            addressables: HashMap::new(),
        },
        thread_count: None,
        description: None,
        word_size: 32,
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

    #[test]
    fn test_machine_resolve_max_transfer_size() {
        let mut machine = MACHINE.clone();

        // No explicit maximum transfer size: falls back to the word size.
        assert_eq!(machine.resolve_max_transfer_size(), 32);

        machine.word_size = 64;
        assert_eq!(machine.resolve_max_transfer_size(), 64);

        // Explicit maximum transfer size overrides the word size, whether
        // larger or smaller.
        machine.max_transfer_size = Some(128);
        assert_eq!(machine.resolve_max_transfer_size(), 128);

        machine.max_transfer_size = Some(8);
        assert_eq!(machine.resolve_max_transfer_size(), 8);
    }
}
