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
use super::addressable::Addressable;
use super::declaration::Declaration;
use super::description::{Described, Description};
use super::indexing::Indexing;
use super::overlappings::Overlappings;
use super::parameter::Parameter;
use super::referenceable::Referenceable;
use super::{Override, Resolve};
use crate::model::VisitCursor;
use crate::{loader, model::instance::InstanceAddressable};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum PeripheralEndianness {
    #[serde(rename = "little")]
    Little,
    #[serde(rename = "big")]
    Big,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PeripheralArchitectureInstructionSet {
    RV32I,
    RV32E,
    RV64E,
    RV64I,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeripheralArchitecture {
    pub instruction_set: PeripheralArchitectureInstructionSet,
    pub extensions: Vec<Identifier>,
    pub endianness: PeripheralEndianness,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Peripheral {
    pub name: Identifier,
    pub base: Option<String>,
    pub description: Option<Description>,
    pub instance: Option<Identifier>,
    pub word_size: Option<u32>,
    pub declarations: Option<HashMap<Identifier, Declaration>>,
    pub addressables: HashMap<Identifier, Referenceable<Addressable>>,
    pub overlappings: Option<Overlappings>,
    pub parameters: Option<HashMap<Identifier, Parameter>>,
    pub vendor: Option<Vendor>,
    #[serde(skip)]
    pub indexing: Option<Indexing>,
    pub architecture: Option<PeripheralArchitecture>,
    pub license: Option<String>,
}

impl Described for Peripheral {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Resolve for Peripheral {
    fn resolve(
        &mut self,
        meta_model_search_path: &Option<PathBuf>,
        include_search_path: &PathBuf,
        dependencies: &mut HashSet<PathBuf>,
    ) -> loader::Result<()> {
        for (key, reference) in &mut self.addressables {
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
                        "Missing reference parameters peripheral instantiation '{key}'."
                    )));
                }
            }
        }

        Ok(())
    }
}

impl Override for Peripheral {
    fn override_attributes(
        &mut self,
        base: &Option<String>,
        _: &Option<String>,
        indexing: &Option<Indexing>,
        _: &Option<i64>,
    ) {
        if let Some(b) = base {
            self.base = Some(b.clone());
        }

        if let Some(i) = indexing {
            self.indexing = Some(i.clone());
        }
    }
}

impl<'a> super::Visit<'a> for Peripheral {
    fn visit_with_cursor(
        &'a self,
        visitor: &dyn super::Visitor,
        cursor: &mut VisitCursor<'a>,
    ) -> bool {
        let mut proceed = visitor.peripheral(cursor);

        if proceed {
            for (key, reference) in &self.addressables {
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
                        proceed = addressable.visit_with_cursor(visitor, cursor);
                        cursor.addressables.pop();
                    }
                }

                if !proceed {
                    break;
                }
            }
        }

        proceed
    }
}
