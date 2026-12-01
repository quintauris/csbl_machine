// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use serde::{Deserialize, Serialize};

use super::description::Description;
use super::vendor::Vendor;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResetType {
    pub description: Option<Description>,
    pub vendor: Option<Vendor>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResetAction {
    pub description: Option<Description>,
    pub value: String,
    pub mask: Option<String>,
    pub vendor: Option<Vendor>,
}
