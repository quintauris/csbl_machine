// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::Identifier;
use super::Vendor;
use super::indexing::Indexing;
use crate::evaluator::Expression;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstanceThreadGroup {
    pub thread_count: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstancePeripheral {
    pub base: Option<Expression>,
    pub indexing: Option<Indexing>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstanceAddressable {
    pub offset: Option<Expression>,
    pub indexing: Option<Indexing>,
}

pub type InstanceRegister = InstanceAddressable;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstanceField {
    pub position: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Instance {
    pub instance_of: Identifier,
    pub thread_group: Option<InstanceThreadGroup>,
    pub peripheral: Option<InstancePeripheral>,
    pub addressable: Option<InstanceAddressable>,
    pub register: Option<InstanceRegister>,
    pub field: Option<InstanceField>,
    pub substitutions: Option<HashMap<Identifier, String>>,
    pub vendor: Option<Vendor>,
}
