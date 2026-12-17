// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::Identifier;
use super::Vendor;
use super::addressable::Addressable;
use super::description::{Described, Description};
use super::indexing::Indexing;
use super::peripheral::Peripheral;
use super::register::Register;
use super::reset::ResetAction;
use super::thread_group::ThreadGroup;
use super::value::Value;
use super::{Override, Resolve};
use crate::evaluator;
use crate::loader::Result;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum FieldAction {
    None,
    #[serde(rename = "clear")]
    Clear,
    #[serde(rename = "set")]
    Set,
    #[serde(rename = "toggle")]
    Toggle,
    #[serde(rename = "modify")]
    Modify,
    #[serde(rename = "modify_external")]
    ModifyExternal,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum FieldReadPolicy {
    #[serde(rename = "ignore")]
    Ignore,
    #[serde(rename = "legal")]
    Legal,
    #[serde(rename = "any")]
    Any,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum FieldWritePolicy {
    #[serde(rename = "preserve")]
    Preserve,
    #[serde(rename = "legal")]
    Legal,
    #[serde(rename = "any")]
    Any,
}

type FieldOnRead = FieldAction;
type FieldOnWrite = HashMap<String, FieldAction>;
type FieldOnReset = ResetAction;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Field {
    pub description: Option<Description>,
    pub position: Option<i64>,
    pub length: Option<i64>,
    pub values: Option<HashMap<Identifier, Value>>,
    pub read_values: Option<HashMap<Identifier, Value>>,
    pub write_values: Option<HashMap<Identifier, Value>>,
    pub ranges: Option<Vec<(String, String)>>,
    pub on_read: Option<FieldOnRead>,
    pub on_write: Option<FieldOnWrite>,
    pub on_reset: Option<FieldOnReset>,
    pub read_policy: Option<FieldReadPolicy>,
    pub write_policy: Option<FieldWritePolicy>,
    pub hw_volatile: Option<bool>,
    pub vendor: Option<Vendor>,
}

impl Described for Field {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Resolve for Field {}

impl Override for Field {
    fn override_attributes(
        &mut self,
        _: &Option<String>,
        _: &Option<String>,
        _: &Option<Indexing>,
        position: &Option<i64>,
        _: &Option<i64>,
    ) {
        if let Some(p) = position {
            self.position = Some(*p);
        }
    }
}

impl Field {
    #[allow(unused)]
    pub fn resolve_position(
        &self,
        register: &Register,
        addressable: &Addressable,
        peripheral: &Peripheral,
        thread_group: &ThreadGroup,
    ) -> Result<i64> {
        match self.position {
            Some(p) => {
                if p < 0 {
                    let w = register.resolve_width(&addressable, &peripheral, &thread_group)?;

                    Ok(w + (p as i64))
                } else {
                    Ok(p as i64)
                }
            }
            None => Ok(0),
        }
    }

    #[allow(unused)]
    pub fn resolve_length(
        &self,
        register: &Register,
        addressable: &Addressable,
        peripheral: &Peripheral,
        machine: &ThreadGroup,
    ) -> Result<i64> {
        let width = register.resolve_width(&addressable, &peripheral, &machine)?;
        let position = self.resolve_position(register, &addressable, &peripheral, &machine)?;

        Ok(self.length.unwrap_or(width - position))
    }

    #[allow(unused)]
    pub fn resolve_volatility(&self) -> bool {
        return self.hw_volatile.unwrap_or(false);
    }

    #[allow(unused)]
    pub fn resolve_on_read(&self) -> FieldOnRead {
        match &self.on_read {
            Some(o) => o.clone(),
            None => FieldOnRead::None,
        }
    }

    #[allow(unused)]
    pub fn on_write_iter(&self) -> impl Iterator<Item = (Option<i64>, FieldAction)> {
        self.on_write
            .iter()
            .flatten()
            .map(|w| (evaluator::parse_expression(w.0).ok(), w.1.clone()))
    }

    #[allow(unused)]
    pub fn resolve_read_policy(&self) -> FieldReadPolicy {
        self.read_policy.clone().unwrap_or(FieldReadPolicy::Any)
    }

    #[allow(unused)]
    pub fn resolve_write_policy(&self) -> FieldWritePolicy {
        self.write_policy.clone().unwrap_or(FieldWritePolicy::Any)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;
    use crate::model::tests::{ADDRESSABLE, FIELD, MACHINE, PERIPHERAL, REGISTER};

    #[test]
    fn test_field_resolve_position() {
        let machine = &MACHINE;
        let peripheral = &PERIPHERAL;
        let addressable = &ADDRESSABLE;
        let register = &REGISTER;
        let mut field = FIELD.clone();

        assert_eq!(
            field.resolve_position(&register, &addressable, &peripheral, &machine),
            Ok(0)
        );
        field.position = Some(5);
        assert_eq!(
            field.resolve_position(&register, &addressable, &peripheral, &machine),
            Ok(5)
        );
    }

    #[test]
    fn test_field_resolve_length() {
        let machine = &MACHINE;
        let peripheral = &PERIPHERAL;
        let addressable = &ADDRESSABLE;
        let register = &REGISTER;
        let mut field = FIELD.clone();

        assert_eq!(
            field.resolve_length(&register, &addressable, &peripheral, &machine),
            Ok(128)
        );
        field.position = Some(16);
        assert_eq!(
            field.resolve_length(&register, &addressable, &peripheral, &machine),
            Ok(112)
        );
        field.length = Some(8);
        assert_eq!(
            field.resolve_length(&register, &addressable, &peripheral, &machine),
            Ok(8)
        );
    }

    #[test]
    fn test_field_resolve_volatility() {
        let mut field = FIELD.clone();

        assert_eq!(field.resolve_volatility(), false);

        field.hw_volatile = Some(false);
        assert_eq!(field.resolve_volatility(), false);

        field.hw_volatile = Some(true);
        assert_eq!(field.resolve_volatility(), true);
    }

    #[test]
    fn test_field_resolve_on_read() {
        let mut field = FIELD.clone();

        // No explicit on-read behavior: defaults to no actions.
        assert_eq!(field.resolve_on_read(), FieldAction::None);

        field.on_read = Some(FieldAction::Clear);
        assert_eq!(field.resolve_on_read(), FieldAction::Clear);
    }

    #[test]
    fn test_field_on_write_iter() {
        let mut field = FIELD.clone();

        // No on-write behavior: nothing to iterate over.
        assert_eq!(field.on_write_iter().count(), 0);

        // Keys are binary strings and are decoded into their numeric value.
        field.on_write = Some(HashMap::from([
            (String::from("0xAB"), FieldAction::Clear),
            (String::from("0b10"), FieldAction::Set),
            (String::from("123"), FieldAction::ModifyExternal),
            (String::from("456"), FieldAction::Toggle),
        ]));

        let mut on_write: Vec<(Option<i64>, FieldAction)> = field.on_write_iter().collect();
        on_write.sort_by_key(|x| x.0);

        assert_eq!(on_write.len(), 4);
        assert_eq!(on_write[0], (Some(2), FieldAction::Set));
        assert_eq!(on_write[1], (Some(123), FieldAction::ModifyExternal));
        assert_eq!(on_write[2], (Some(0xAB), FieldAction::Clear));
        assert_eq!(on_write[3], (Some(456), FieldAction::Toggle));
    }

    #[test]
    fn test_field_resolve_read_policy() {
        let mut field = FIELD.clone();

        // No explicit read policy: defaults to any.
        assert!(matches!(field.resolve_read_policy(), FieldReadPolicy::Any));

        // An explicit read policy is returned as is.
        field.read_policy = Some(FieldReadPolicy::Ignore);
        assert!(matches!(
            field.resolve_read_policy(),
            FieldReadPolicy::Ignore
        ));

        field.read_policy = Some(FieldReadPolicy::Legal);
        assert!(matches!(
            field.resolve_read_policy(),
            FieldReadPolicy::Legal
        ));

        field.read_policy = Some(FieldReadPolicy::Any);
        assert!(matches!(field.resolve_read_policy(), FieldReadPolicy::Any));
    }

    #[test]
    fn test_field_resolve_write_policy() {
        let mut field = FIELD.clone();

        // No explicit write policy: defaults to any.
        assert!(matches!(
            field.resolve_write_policy(),
            FieldWritePolicy::Any
        ));

        // An explicit write policy is returned as is.
        field.write_policy = Some(FieldWritePolicy::Preserve);
        assert!(matches!(
            field.resolve_write_policy(),
            FieldWritePolicy::Preserve
        ));

        field.write_policy = Some(FieldWritePolicy::Legal);
        assert!(matches!(
            field.resolve_write_policy(),
            FieldWritePolicy::Legal
        ));

        field.write_policy = Some(FieldWritePolicy::Any);
        assert!(matches!(
            field.resolve_write_policy(),
            FieldWritePolicy::Any
        ));
    }
}
