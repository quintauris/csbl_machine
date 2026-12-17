// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::Identifier;
use super::Vendor;
use super::addressable::Addressable;
use super::description::{Described, Description};
use super::field::Field;
use super::peripheral::Peripheral;
use super::register::Register;
use super::thread_group::ThreadGroup;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Declaration {
    pub import: Option<String>,
    pub description: Option<Description>,
    pub substitutions: Option<HashMap<Identifier, String>>,
    pub vendor: Option<Vendor>,
    pub thread_group: Option<ThreadGroup>,
    pub peripheral: Option<Peripheral>,
    pub addressable: Option<Addressable>,
    pub register: Option<Register>,
    pub field: Option<Field>,
}

impl Described for Declaration {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}
