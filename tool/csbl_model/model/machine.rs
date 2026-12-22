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
use super::overlappings::Overlappings;
use super::peripheral::Peripheral;
use super::referenceable::Referenceable;
use crate::loader;
use crate::model::Visit;
use crate::model::VisitCursor;
use crate::model::field::Field;
use crate::model::register::Register;
use crate::model::{Selector, instance::InstanceThreadGroup, thread_group::ThreadGroup};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Machine {
    pub meta_model_version: String,
    pub description: Option<Description>,
    pub declarations: Option<HashMap<Identifier, Declaration>>,
    pub thread_groups: HashMap<Identifier, Referenceable<ThreadGroup>>,
    pub overlappings: Option<Overlappings>,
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
        meta_model_search_path: &Option<PathBuf>,
        include_search_path: &PathBuf,
        dependencies: &mut HashSet<PathBuf>,
    ) -> loader::Result<()> {
        for (key, reference) in &mut self.thread_groups {
            let reference_thread_group = match reference {
                Referenceable::Reference(r) => r.thread_group.clone(),
                Referenceable::Inplace(i) => Some(InstanceThreadGroup {
                    thread_count: i.thread_count.clone(),
                }),
            };

            match reference_thread_group {
                Some(_) => {
                    reference.resolve(
                        &self.declarations,
                        meta_model_search_path,
                        include_search_path,
                        dependencies,
                    )?;

                    let thread_group = reference.dereference_mut();

                    thread_group.resolve(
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

struct ThreadGroupLookupVisitor<'a> {
    selector: &'a Selector,
}

impl super::Visitor for ThreadGroupLookupVisitor<'_> {
    fn thread_group(&self, cursor: &VisitCursor) -> bool {
        return *self.selector != cursor.selector();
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
    pub fn lookup_thread_group(&self, selector: &Selector) -> Option<&ThreadGroup> {
        let mut cursor = VisitCursor::default();

        if self.visit_with_cursor(
            &ThreadGroupLookupVisitor { selector: selector },
            &mut cursor,
        ) {
            None
        } else {
            Some(cursor.thread_group.unwrap().1)
        }
    }

    #[allow(unused)]
    pub fn lookup_peripheral(&self, selector: &Selector) -> Option<&Peripheral> {
        let mut cursor = VisitCursor::default();

        if self.visit_with_cursor(&PeripheralLookupVisitor { selector: selector }, &mut cursor) {
            None
        } else {
            Some(cursor.peripheral.unwrap().1)
        }
    }

    #[allow(unused)]
    pub fn lookup_addressable(&self, selector: &Selector) -> Option<&Addressable> {
        let mut cursor = VisitCursor::default();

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
        let mut cursor = VisitCursor::default();

        if self.visit_with_cursor(&RegisterLookupVisitor { selector: selector }, &mut cursor) {
            None
        } else {
            Some(cursor.register.unwrap().1)
        }
    }

    #[allow(unused)]
    pub fn lookup_field(&self, selector: &Selector) -> Option<&Field> {
        let mut cursor = VisitCursor::default();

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

        for (key, reference) in &self.thread_groups {
            let machine = reference.dereference();

            cursor.thread_group = Some((key, machine));
            proceed = machine.visit_with_cursor(visitor, cursor);

            if !proceed {
                break;
            }
        }

        proceed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evaluator::Expression;
    use crate::model::addressable::{AddressableDefaults, AddressableRegisterDefaults};
    use crate::model::thread_group::{
        ThreadGroupArchitecture, ThreadGroupEndianness, ThreadGroupInstructionSet,
    };
    use once_cell::sync::Lazy;
    use std::{assert_eq, vec};

    static FOO: Lazy<Machine> = Lazy::new(|| Machine {
        meta_model_version: String::new(),
        description: None,
        declarations: None,
        thread_groups: HashMap::from([(
            String::from("cpu0"),
            Referenceable::Inplace(ThreadGroup {
                architecture: ThreadGroupArchitecture {
                    instruction_set: ThreadGroupInstructionSet::RV32I,
                    extensions: vec![],
                    endianness: ThreadGroupEndianness::Little,
                    addressables: HashMap::new(),
                },
                thread_count: Some(1),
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
                                declarations: None,
                                fields: HashMap::from([(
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
                                )]),
                                overlappings: None,
                                access_policy: None,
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
                        register_size: None,
                        declarations: None,
                        addressables: HashMap::new(),
                        overlappings: None,
                        parameters: None,
                        vendor: None,
                        indexing: None,
                        license: None,
                    }),
                )]),
                overlappings: None,
                reset_types: None,
                mappings: None,
                parameters: HashMap::new(),
                vendor: None,
                license: None,
            }),
        )]),
        overlappings: None,
        vendor: None,
        license: None,
    });

    #[test]
    fn test_machine_lookup_thread_group() {
        let foo = &FOO;
        let lookup = foo.lookup_thread_group(&Selector::from("/thread_groups/cpu0"));

        assert!(lookup.is_some());
    }

    #[test]
    fn test_machine_lookup_peripheral() {
        let foo = &FOO;
        let lookup =
            foo.lookup_peripheral(&Selector::from("/thread_groups/cpu0/peripherals/periph0"));

        assert!(lookup.is_some());
        assert_eq!(lookup.unwrap().name, String::from("periph"));
    }

    #[test]
    fn test_machine_lookup_addressable() {
        let foo = &FOO;
        let lookup = foo.lookup_addressable(&Selector::from("/thread_groups/cpu0/memory_map/mem0"));

        assert!(lookup.is_some());
        assert_eq!(lookup.unwrap().size, Expression::from("1024"))
    }
    #[test]
    fn test_machine_lookup_register() {
        let foo = &FOO;
        let lookup = foo.lookup_register(&Selector::from(
            "/thread_groups/cpu0/memory_map/mem0/registers/reg0",
        ));

        assert!(lookup.is_some());
        assert_eq!(lookup.unwrap().offset, Some(Expression::from("0")));
    }

    #[test]
    fn test_machine_lookup_field() {
        let foo = &FOO;
        let lookup = foo.lookup_field(&Selector::from(
            "/thread_groups/cpu0/memory_map/mem0/registers/reg0/fields/field0",
        ));

        assert!(lookup.is_some());
        assert_eq!(lookup.unwrap().position, Some(3));
    }
}
