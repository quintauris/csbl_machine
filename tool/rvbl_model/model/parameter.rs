// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use serde::{Deserialize, Serialize};

use crate::evaluator::Expression;

use super::Vendor;
use super::description::{Described, Description};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ParameterStage {
    #[serde(rename = "compile")]
    Compile,
    #[serde(rename = "link")]
    Link,
    #[serde(rename = "run")]
    Run,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ParameterClass {
    #[serde(rename = "uint8")]
    Uint8,
    #[serde(rename = "uint16")]
    Uint16,
    #[serde(rename = "uint32")]
    Uint32,
    #[serde(rename = "uint64")]
    Uint64,
    #[serde(rename = "uint128")]
    Uint128,
    #[serde(rename = "int8")]
    Int8,
    #[serde(rename = "int16")]
    Int16,
    #[serde(rename = "int32")]
    Int32,
    #[serde(rename = "int64")]
    Int64,
    #[serde(rename = "int128")]
    Int128,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Parameter {
    pub description: Option<Description>,
    pub stage: ParameterStage,
    pub class: ParameterClass,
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
