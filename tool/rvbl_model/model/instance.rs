// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::Identifier;
use super::Vendor;
use super::indexing::Indexing;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstancePeripheral {
    pub base: Option<String>,
    pub indexing: Option<Indexing>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstanceRegister {
    pub offset: Option<String>,
    pub indexing: Option<Indexing>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstanceField {
    pub position: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Instance {
    pub instance_of: Identifier,
    pub peripheral: Option<InstancePeripheral>,
    pub register: Option<InstanceRegister>,
    pub field: Option<InstanceField>,
    pub substitutions: Option<HashMap<String, String>>,
    pub vendor: Option<Vendor>,
}
