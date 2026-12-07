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
use crate::model::Selector;
use crate::model::Visit;
use crate::model::VisitCursor;
use crate::model::field::Field;
use crate::model::register::Register;
use crate::{loader, model::instance::InstanceAddressable};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MachineOverlappings {
    pub memory_map: Option<Overlappings>,
    pub peripherals: Option<Overlappings>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MachineMappings {
    pub reset_values: Option<HashMap<Identifier, HashMap<Identifier, ResetAction>>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Machine {
    pub name: Identifier,
    pub meta_model_version: String,
    pub description: Option<Description>,
    pub word_size: u32,
    pub max_transfer_size: Option<u32>,
    pub declarations: Option<HashMap<Identifier, Declaration>>,
    pub memory_map: HashMap<Identifier, Referenceable<Addressable>>,
    pub peripherals: HashMap<Identifier, Referenceable<Peripheral>>,
    pub overlappings: Option<MachineOverlappings>,
    pub reset_types: Option<HashMap<Identifier, ResetType>>,
    pub mappings: Option<MachineMappings>,
    pub parameters: HashMap<Identifier, Parameter>,
    pub vendor: Option<Vendor>,
    pub license: Option<String>,
}

impl Described for Machine {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Resolve for Machine {
    fn resolve(
        &mut self,
        meta_model_search_path: &PathBuf,
        include_search_path: &PathBuf,
        dependencies: &mut HashSet<PathBuf>,
    ) -> loader::Result<()> {
        for (key, reference) in &mut self.memory_map {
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

                    if let Ok(addressable) = reference.dereference_mut() {
                        addressable.offset = parameters.offset.clone();
                        addressable.indexing = parameters.indexing.clone();
                        addressable.resolve(
                            meta_model_search_path,
                            include_search_path,
                            dependencies,
                        )?;
                    }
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

                    if let Ok(peripheral) = reference.dereference_mut() {
                        peripheral.instance = Some(key.clone());
                        peripheral.base = parameters.base.clone();
                        peripheral.indexing = parameters.indexing.clone();
                        peripheral.resolve(
                            meta_model_search_path,
                            include_search_path,
                            dependencies,
                        )?;
                    }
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

struct PeripheralLookupVisitor<'a> {
    selector: &'a Selector,
}

impl super::Visitor for PeripheralLookupVisitor<'_> {
    fn peripheral(&self, cursor: &VisitCursor) -> bool {
        return *self.selector != cursor.selector();
    }
}

struct AddressableLookupVisitor<'a> {
    selector: &'a Selector,
}

impl super::Visitor for AddressableLookupVisitor<'_> {
    fn addressable(&self, cursor: &VisitCursor) -> bool {
        return *self.selector != cursor.selector();
    }
}

struct RegisterLookupVisitor<'a> {
    selector: &'a Selector,
}

impl super::Visitor for RegisterLookupVisitor<'_> {
    fn register(&self, cursor: &VisitCursor) -> bool {
        return *self.selector != cursor.selector();
    }
}

struct FieldLookupVisitor<'a> {
    selector: &'a Selector,
}

impl super::Visitor for FieldLookupVisitor<'_> {
    fn field(&self, cursor: &VisitCursor) -> bool {
        return *self.selector != cursor.selector();
    }
}

impl Machine {
    #[allow(unused)]
    pub fn resolve_max_transfer_size(&self) -> u32 {
        self.max_transfer_size.unwrap_or(self.word_size)
    }

    #[allow(unused)]
    pub fn lookup_peripheral(&self, selector: &Selector) -> Option<&Peripheral> {
        let mut cursor = VisitCursor {
            peripheral: None,
            addressables: vec![],
            register: None,
            field: None,
        };

        if self.visit_with_cursor(&PeripheralLookupVisitor { selector: selector }, &mut cursor) {
            None
        } else {
            Some(cursor.peripheral.unwrap().1)
        }
    }

    #[allow(unused)]
    pub fn lookup_addressable(&self, selector: &Selector) -> Option<&Addressable> {
        let mut cursor = VisitCursor {
            peripheral: None,
            addressables: vec![],
            register: None,
            field: None,
        };

        if self.visit_with_cursor(
            &AddressableLookupVisitor { selector: selector },
            &mut cursor,
        ) {
            None
        } else {
            Some(cursor.addressables.last().unwrap().1)
        }
    }

    #[allow(unused)]
    pub fn lookup_register(&self, selector: &Selector) -> Option<&Register> {
        let mut cursor = VisitCursor {
            peripheral: None,
            addressables: vec![],
            register: None,
            field: None,
        };

        if self.visit_with_cursor(&RegisterLookupVisitor { selector: selector }, &mut cursor) {
            None
        } else {
            Some(cursor.register.unwrap().1)
        }
    }

    #[allow(unused)]
    pub fn lookup_field(&self, selector: &Selector) -> Option<&Field> {
        let mut cursor = VisitCursor {
            peripheral: None,
            addressables: vec![],
            register: None,
            field: None,
        };

        if self.visit_with_cursor(&FieldLookupVisitor { selector: selector }, &mut cursor) {
            None
        } else {
            Some(cursor.field.unwrap().1)
        }
    }
}

impl<'a> super::Visit<'a> for Machine {
    fn visit_with_cursor(
        &'a self,
        visitor: &dyn super::Visitor,
        cursor: &mut VisitCursor<'a>,
    ) -> bool {
        let mut proceed = true;

        if proceed {
            for (key, reference) in &self.peripherals {
                if let Ok(peripheral) = reference.dereference() {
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
                }
                if !proceed {
                    break;
                }
            }
        }

        if proceed {
            cursor.peripheral = None;

            for (key, reference) in &self.memory_map {
                if let Ok(addressable) = reference.dereference() {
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
                    }
                }
                if !proceed {
                    break;
                }
            }
        }

        if proceed {
            cursor.addressables.clear();
        }

        proceed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evaluator::Expression;
    use crate::model::addressable::{AddressableDefaults, AddressableRegisterDefaults};
    use once_cell::sync::Lazy;
    use std::assert_eq;

    static MACHINE: Lazy<Machine> = Lazy::new(|| Machine {
        name: Identifier::new(),
        meta_model_version: String::new(),
        description: None,
        word_size: 32,
        max_transfer_size: None,
        declarations: None,
        memory_map: HashMap::from([(
            String::from("mem0"),
            Referenceable::Inplace(Addressable {
                description: None,
                offset: None,
                size: Expression::from("1024"),
                declarations: None,
                registers: Some(HashMap::from([(
                    String::from("reg0"),
                    Referenceable::Inplace(Register {
                        description: None,
                        class: None,
                        offset: Some(Expression::from("0")),
                        width: None,
                        hw_volatile: None,
                        declarations: None,
                        values: None,
                        fields: Some(HashMap::from([(
                            String::from("field0"),
                            Referenceable::Inplace(Field {
                                description: None,
                                position: Some(3),
                                length: None,
                                values: None,
                                read_values: None,
                                write_values: None,
                                ranges: None,
                                on_read: None,
                                on_write: None,
                                on_reset: None,
                                read_policy: None,
                                write_policy: None,
                                hw_volatile: None,
                                vendor: None,
                            }),
                        )])),
                        overlappings: None,
                        access_policy: None,
                        on_reset: None,
                        vendor: None,
                        indexing: None,
                    }),
                )])),
                overlappings: None,
                read: None,
                write: None,
                execute: None,
                attributes: None,
                vendor: None,
                indexing: None,
                default: AddressableDefaults {
                    register: AddressableRegisterDefaults {
                        class: crate::model::register::RegisterClass::MemoryMapped,
                        width: None,
                        hw_volatile: None,
                        access_policy: None,
                    },
                },
                children: None,
                license: None,
            }),
        )]),
        peripherals: HashMap::from([(
            String::from("periph0"),
            Referenceable::Inplace(Peripheral {
                name: String::from("periph"),
                base: None,
                description: None,
                instance: None,
                word_size: None,
                declarations: None,
                addressables: HashMap::new(),
                overlappings: None,
                parameters: None,
                vendor: None,
                indexing: None,
                architecture: None,
                license: None,
            }),
        )]),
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
    #[test]
    fn test_machine_lookup_peripheral() {
        let machine = &MACHINE;
        let lookup = machine.lookup_peripheral(&Selector::from("/peripherals/periph0"));

        assert!(lookup.is_some());
        assert_eq!(lookup.unwrap().name, String::from("periph"));
    }

    #[test]
    fn test_machine_lookup_addressable() {
        let machine = &MACHINE;
        let lookup = machine.lookup_addressable(&Selector::from("/memory_map/mem0"));

        assert!(lookup.is_some());
        assert_eq!(lookup.unwrap().size, Expression::from("1024"))
    }
    #[test]
    fn test_machine_lookup_register() {
        let machine = &MACHINE;
        let lookup = machine.lookup_register(&Selector::from("/memory_map/mem0/registers/reg0"));

        assert!(lookup.is_some());
        assert_eq!(lookup.unwrap().offset, Some(Expression::from("0")));
    }

    #[test]
    fn test_machine_lookup_field() {
        let machine = &MACHINE;
        let lookup = machine.lookup_field(&Selector::from(
            "/memory_map/mem0/registers/reg0/fields/field0",
        ));

        assert!(lookup.is_some());
        assert_eq!(lookup.unwrap().position, Some(3));
    }
}
