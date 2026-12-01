// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::{collections::HashMap, path::PathBuf};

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
use crate::loader;

#[derive(Serialize, Deserialize, Debug)]
pub struct MachineOverlappings {
    pub memory_map: Option<Overlappings>,
    pub peripherals: Option<Overlappings>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MachineMappings {
    pub reset_values: Option<HashMap<Identifier, HashMap<Identifier, ResetAction>>>,
}

#[derive(Serialize, Deserialize, Debug)]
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
    ) -> loader::Result<()> {
        for (_, reference) in &mut self.memory_map {
            reference.resolve(
                &self.declarations,
                meta_model_search_path,
                include_search_path,
            )?;
        }

        for (key, reference) in &mut self.peripherals {
            let mut reference_peripheral: Option<InstancePeripheral> = None;

            match reference {
                Referenceable::Reference(r) => reference_peripheral = r.peripheral.clone(),
                Referenceable::Inplace(_) => {}
            }

            match reference_peripheral {
                Some(parameters) => {
                    reference.resolve(
                        &self.declarations,
                        meta_model_search_path,
                        include_search_path,
                    )?;

                    if let Ok(peripheral) = reference.dereference_mut() {
                        peripheral.instance = Some(key.clone());
                        peripheral.base = parameters.base.clone();
                        peripheral.resolve(meta_model_search_path, include_search_path)?;
                    }
                }
                None => {
                    return Err(loader::Error::ValidationError(format!(
                        "Missing reference parameters."
                    )));
                }
            }
        }

        Ok(())
    }
}

impl Machine {
    #[allow(unused)]
    fn resolve_max_transfer_size(&self) -> u32 {
        self.max_transfer_size.unwrap_or(self.word_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_machine_resolve_max_transfer_size() {
        let mut machine = Machine {
            name: Identifier::new(),
            meta_model_version: String::new(),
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
        };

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
