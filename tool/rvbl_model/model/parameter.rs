// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use serde::{Deserialize, Serialize};

use crate::evaluator::Expression;

use super::Vendor;
use super::description::{Described, Description};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Parameter {
    pub description: Option<Description>,
    pub stage: String,
    pub class: String,
    pub value: Option<Expression>,
    pub vendor: Option<Vendor>,
}

impl Described for Parameter {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}
