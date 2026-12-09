// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use super::Identifier;
use super::Vendor;
use super::VisitCursor;
use super::declaration::Declaration;
use super::description::{Described, Description};
use super::indexing::Indexing;
use super::overlappings::Overlappings;
use super::peripheral::Peripheral;
use super::referenceable::Referenceable;
use super::register::{Register, RegisterAccessPolicy, RegisterClass};
use super::{Override, Resolve};
use crate::{
    evaluator::{self, Expression},
    loader,
    model::instance::{InstanceAddressable, InstanceRegister},
};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum AddressableAttributesAtomicityAmoSupport {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "swap")]
    Swap,
    #[serde(rename = "logical")]
    Logical,
    #[serde(rename = "arithmetic")]
    Arithmetic,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum AddressableAttributesAtomictiyReservability {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "non_eventual")]
    NonEventual,
    #[serde(rename = "eventual")]
    Eventual,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum AddressableAttributesAtomictiyMemoryOrdering {
    #[serde(rename = "main")]
    Main,
    #[serde(rename = "io")]
    Io,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddressableAttributesAtomicity {
    pub amo_support: Option<AddressableAttributesAtomicityAmoSupport>,
    pub reservability: Option<AddressableAttributesAtomictiyReservability>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddressableAttributes {
    pub atomicity: Option<AddressableAttributesAtomicity>,
    pub misaligned_atomicity_granule: Option<u32>,
    pub memory_ordering: Option<AddressableAttributesAtomictiyMemoryOrdering>,
    pub coherent: Option<bool>,
    pub cacheable: Option<bool>,
    pub idempotent: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddressableRegisterDefaults {
    pub class: RegisterClass,
    pub width: Option<u32>,
    pub hw_volatile: Option<bool>,
    pub access_policy: Option<RegisterAccessPolicy>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddressableDefaults {
    pub register: AddressableRegisterDefaults,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Addressable {
    pub description: Option<Description>,
    pub offset: Option<Expression>,
    pub size: Expression,
    pub declarations: Option<HashMap<Identifier, Declaration>>,
    pub registers: Option<HashMap<Identifier, Referenceable<Register>>>,
    pub overlappings: Option<Overlappings>,
    pub read: Option<bool>,
    pub write: Option<bool>,
    pub execute: Option<bool>,
    pub attributes: Option<AddressableAttributes>,
    pub vendor: Option<Vendor>,
    pub indexing: Option<Indexing>,
    pub default: AddressableDefaults,
    pub children: Option<HashMap<Identifier, Referenceable<Addressable>>>,
    pub license: Option<String>,
}

impl Described for Addressable {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Override for Addressable {
    fn override_attributes(
        &mut self,
        _: &Option<String>,
        offset: &Option<String>,
        indexing: &Option<Indexing>,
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

impl Resolve for Addressable {
    fn resolve(
        &mut self,
        meta_model_search_path: &Option<PathBuf>,
        include_search_path: &PathBuf,
        dependencies: &mut HashSet<PathBuf>,
    ) -> loader::Result<()> {
        for (key, reference) in &mut self.registers.iter_mut().flatten() {
            let reference_register = match reference {
                Referenceable::Reference(r) => r.register.clone(),
                Referenceable::Inplace(i) => Some(InstanceRegister {
                    offset: i.offset.clone(),
                    indexing: i.indexing.clone(),
                }),
            };

            match reference_register {
                Some(parameters) => {
                    reference.resolve(
                        &self.declarations,
                        meta_model_search_path,
                        include_search_path,
                        dependencies,
                    )?;

                    if let Ok(register) = reference.dereference_mut() {
                        register.offset = parameters.offset.clone();
                        register.indexing = parameters.indexing.clone();
                        register.resolve(
                            meta_model_search_path,
                            include_search_path,
                            dependencies,
                        )?;
                    }
                }
                None => {
                    return Err(loader::Error::ValidationError(format!(
                        "Missing reference parameters in register instantiation '{key}'."
                    )));
                }
            }
        }

        for (key, reference) in &mut self.children.iter_mut().flatten() {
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

        Ok(())
    }
}

impl<'a> super::Visit<'a> for Addressable {
    fn visit_with_cursor(
        &'a self,
        visitor: &dyn super::Visitor,
        cursor: &mut VisitCursor<'a>,
    ) -> bool {
        let mut proceed = visitor.addressable(cursor);

        if proceed {
            for (key, reference) in self.children.iter().flatten() {
                if let Ok(addressable) = reference.dereference() {
                    if let Some(indexing) = &addressable.indexing {
                        for indexes in indexing.iter_valid_indexes() {
                            cursor.addressables.push((key, addressable, indexes));
                            proceed = addressable.visit_with_cursor(visitor, cursor);
                            cursor.addressables.pop();
                            if !proceed {
                                break;
                            }
                        }
                    } else {
                        cursor.addressables.push((key, addressable, vec![]));
                        addressable.visit_with_cursor(visitor, cursor);
                        cursor.addressables.pop();
                    }
                }

                if !proceed {
                    break;
                }
            }
        }

        if proceed {
            for (key, reference) in self.registers.iter().flatten() {
                if let Ok(register) = reference.dereference() {
                    if let Some(indexing) = &register.indexing {
                        for indexes in indexing.iter_valid_indexes() {
                            cursor.register = Some((key, register, indexes));
                            proceed = register.visit_with_cursor(visitor, cursor);
                            if !proceed {
                                break;
                            }
                        }
                    } else {
                        cursor.register = Some((key, register, vec![]));
                        proceed = register.visit_with_cursor(visitor, cursor);
                    }
                }
                if !proceed {
                    break;
                }
            }
        }

        if proceed {
            cursor.addressables.clear();
            cursor.register = None;
        }

        proceed
    }
}

impl Addressable {
    #[allow(unused)]
    pub fn resolve_offset(&self, peripheral: &Peripheral) -> loader::Result<i64> {
        let base = evaluator::parse_expression_option(&peripheral.base)?;
        let offset = evaluator::parse_expression_option(&self.offset)?;

        Ok(base + offset)
    }
}
