// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use super::Vendor;
use super::addressable::Addressable;
use super::declaration::Declaration;
use super::description::{Described, Description};
use super::field::Field;
use super::indexing::Indexing;
use super::overlappings::Overlappings;
use super::peripheral::Peripheral;
use super::referenceable::Referenceable;
use super::{Identifier, Override, Resolve};
use crate::{
    evaluator::parse_expression_option,
    model::{VisitCursor, instance::InstanceField, thread_group::ThreadGroup},
};
use crate::{loader, loader::Result};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum RegisterAccessPolicy {
    #[serde(rename = "read_only")]
    ReadOnly,
    #[serde(rename = "write_only")]
    WriteOnly,
    #[serde(rename = "read_write")]
    ReadWrite,
    #[serde(rename = "write_only_once")]
    WriteOnce,
    #[serde(rename = "read_write_once")]
    ReadWriteOnce,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum RegisterClass {
    #[serde(rename = "memory_mapped")]
    MemoryMapped,
    #[serde(rename = "control_status")]
    ControlStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Register {
    pub description: Option<Description>,
    pub class: Option<RegisterClass>,
    pub offset: Option<String>,
    pub width: Option<u32>,
    pub declarations: Option<HashMap<Identifier, Declaration>>,
    pub fields: HashMap<Identifier, Referenceable<Field>>,
    pub overlappings: Option<Overlappings>,
    pub access_policy: Option<RegisterAccessPolicy>,
    pub vendor: Option<Vendor>,
    pub indexing: Option<Indexing>,
}

impl Described for Register {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Resolve for Register {
    fn resolve(
        &mut self,
        meta_model_search_path: &Option<PathBuf>,
        include_search_path: &PathBuf,
        dependencies: &mut HashSet<PathBuf>,
    ) -> loader::Result<()> {
        for (key, reference) in &mut self.fields.iter_mut() {
            let reference_field = match reference {
                Referenceable::Reference(r) => r.field.clone(),
                Referenceable::Inplace(i) => Some(InstanceField {
                    position: i.position.clone(),
                }),
            };

            match reference_field {
                Some(parameters) => {
                    reference.resolve(
                        &self.declarations,
                        meta_model_search_path,
                        include_search_path,
                        dependencies,
                    )?;
                    reference.dereference_mut().position = parameters.position.clone();
                }
                None => {
                    return Err(loader::Error::ValidationError(format!(
                        "Missing reference parameters in field instantiation '{key}'."
                    )));
                }
            }
        }

        Ok(())
    }
}

impl Override for Register {
    fn override_attributes(
        &mut self,
        _: &Option<String>,
        offset: &Option<String>,
        indexing: &Option<Indexing>,
        _: &Option<i64>,
        _: &Option<i64>,
    ) {
        if let Some(o) = offset {
            self.offset = Some(o.clone());
        }

        if let Some(i) = indexing {
            self.indexing = Some(i.clone());
        }
    }
}

impl Register {
    #[allow(unused)]
    pub fn resolve_class(&self, addressable: &Addressable) -> RegisterClass {
        match self.class.as_ref() {
            Some(class) => class.clone(),
            None => addressable.default.register.class.clone(),
        }
    }

    pub fn resolve_width(
        &self,
        addressable: &Addressable,
        peripheral: &Peripheral,
        thread_group: &ThreadGroup,
    ) -> Result<i64> {
        Ok(self.width.unwrap_or(
            addressable
                .default
                .register
                .width
                .unwrap_or(peripheral.register_size.unwrap_or(thread_group.word_size)),
        ) as i64)
    }

    #[allow(unused)]
    pub fn resolve_access_policy(&self, addressable: &Addressable) -> RegisterAccessPolicy {
        self.access_policy.clone().unwrap_or(
            addressable
                .default
                .register
                .access_policy
                .clone()
                .unwrap_or(RegisterAccessPolicy::ReadWrite),
        )
    }

    #[allow(unused)]
    pub fn resolve_address(
        &self,
        addressable: &Addressable,
        peripheral: &Peripheral,
    ) -> loader::Result<i64> {
        let base = addressable.resolve_offset(peripheral)?;
        let offset = parse_expression_option(&self.offset)?;

        Ok(base + offset)
    }
}

impl<'a> super::Visit<'a> for Register {
    fn visit_with_cursor(
        &'a self,
        visitor: &dyn super::Visitor,
        cursor: &mut VisitCursor<'a>,
    ) -> bool {
        let mut proceed = visitor.register(cursor);

        if proceed {
            for (key, reference) in self.fields.iter() {
                cursor.field = Some((key, reference.dereference()));
                proceed = visitor.field(&cursor);
                if !proceed {
                    break;
                }
            }
        }

        if proceed {
            cursor.field = None;
        }

        proceed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tests::{ADDRESSABLE, MACHINE, PERIPHERAL, REGISTER};

    #[test]
    fn test_register_resolve_width() {
        let machine = &MACHINE;
        let mut peripheral = PERIPHERAL.clone();
        let mut addressable = ADDRESSABLE.clone();
        let mut register = REGISTER.clone();

        assert_eq!(
            register.resolve_width(&addressable, &peripheral, &machine),
            Ok(128)
        );
        peripheral.register_size = Some(64);
        assert_eq!(
            register.resolve_width(&addressable, &peripheral, &machine),
            Ok(64)
        );
        addressable.default.register.width = Some(32);
        assert_eq!(
            register.resolve_width(&addressable, &peripheral, &machine),
            Ok(32)
        );
        register.width = Some(16);
        assert_eq!(
            register.resolve_width(&addressable, &peripheral, &machine),
            Ok(16)
        );
    }

    #[test]
    fn test_register_resolve_class() {
        let mut addressable = ADDRESSABLE.clone();
        let mut register = REGISTER.clone();

        addressable.default.register.class = RegisterClass::ControlStatus;

        register.class = Some(RegisterClass::MemoryMapped);
        assert_eq!(
            register.resolve_class(&addressable),
            RegisterClass::MemoryMapped
        );

        register.class = None;
        assert_eq!(
            register.resolve_class(&addressable),
            RegisterClass::ControlStatus
        );
    }

    #[test]
    fn test_register_resolve_access_policy() {
        let mut addressable = ADDRESSABLE.clone();
        let mut register = REGISTER.clone();

        // No explicit access policy, no addressable default: defaults to
        // read-write.
        addressable.default.register.access_policy = None;
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadWrite
        ));

        // No explicit access policy: falls back to the addressable default.
        addressable.default.register.access_policy = Some(RegisterAccessPolicy::ReadOnly);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadOnly
        ));

        addressable.default.register.access_policy = Some(RegisterAccessPolicy::WriteOnce);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::WriteOnce
        ));

        // An explicit access policy is returned as is, regardless of the
        // addressable default.
        addressable.default.register.access_policy = Some(RegisterAccessPolicy::ReadOnly);

        register.access_policy = Some(RegisterAccessPolicy::WriteOnly);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::WriteOnly
        ));

        register.access_policy = Some(RegisterAccessPolicy::ReadWrite);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadWrite
        ));

        register.access_policy = Some(RegisterAccessPolicy::WriteOnce);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::WriteOnce
        ));

        register.access_policy = Some(RegisterAccessPolicy::ReadWriteOnce);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadWriteOnce
        ));

        addressable.default.register.access_policy = Some(RegisterAccessPolicy::WriteOnly);
        register.access_policy = Some(RegisterAccessPolicy::ReadOnly);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadOnly
        ));
    }
}
