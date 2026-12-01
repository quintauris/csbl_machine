// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use serde::{Deserialize, Serialize};

use super::description::{Described, Description};
use super::vendor::Vendor;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Value {
    pub description: Option<Description>,
    pub value: String,
    pub vendor: Option<Vendor>,
}

impl Described for Value {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}
