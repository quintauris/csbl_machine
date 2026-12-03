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
use super::machine::Machine;
use super::peripheral::Peripheral;
use super::register::Register;
use super::reset::ResetAction;
use super::value::Value;
use super::{Override, Resolve};
use crate::loader::Result;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum FieldAction {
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

type FieldOnRead = Vec<FieldAction>;
type FieldOnWrite = HashMap<String, Vec<FieldAction>>;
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
        machine: &Machine,
    ) -> Result<i64> {
        match self.position {
            Some(p) => {
                if p < 0 {
                    let w = register.resolve_width(&addressable, &peripheral, &machine)?;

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
        machine: &Machine,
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
            None => vec![],
        }
    }

    #[allow(unused)]
    pub fn on_write_iter(&self) -> impl Iterator<Item = (Option<usize>, Vec<FieldAction>)> {
        self.on_write
            .iter()
            .flatten()
            .map(|w| (usize::from_str_radix(w.0, 2).ok(), w.1.clone()))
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
        assert!(field.resolve_on_read().is_empty());

        field.on_read = Some(vec![FieldAction::Clear]);
        let on_read = field.resolve_on_read();
        assert_eq!(on_read.len(), 1);
        assert!(matches!(on_read[0], FieldAction::Clear));

        // Multiple actions are returned as is, preserving their order.
        field.on_read = Some(vec![FieldAction::Toggle, FieldAction::Modify]);
        let on_read = field.resolve_on_read();
        assert_eq!(on_read.len(), 2);
        assert!(matches!(on_read[0], FieldAction::Toggle));
        assert!(matches!(on_read[1], FieldAction::Modify));
    }

    #[test]
    fn test_field_on_write_iter() {
        let mut field = FIELD.clone();

        // No on-write behavior: nothing to iterate over.
        assert_eq!(field.on_write_iter().count(), 0);

        // Keys are binary strings and are decoded into their numeric value.
        field.on_write = Some(HashMap::from([
            (String::from("1"), vec![FieldAction::Clear]),
            (String::from("10"), vec![FieldAction::Set]),
            (
                String::from("0101"),
                vec![FieldAction::Toggle, FieldAction::ModifyExternal],
            ),
            (String::from("123"), vec![FieldAction::Toggle]),
        ]));

        let mut on_write: Vec<(Option<usize>, Vec<FieldAction>)> = field.on_write_iter().collect();
        // Keys that are not valid binary strings decode to None, which sorts
        // before any Some.
        on_write.sort_by_key(|w| w.0);

        assert_eq!(on_write.len(), 4);
        assert!(matches!(on_write[0], (None, ref a) if matches!(a[..], [FieldAction::Toggle])));
        assert!(matches!(on_write[1], (Some(1), ref a) if matches!(a[..], [FieldAction::Clear])));
        assert!(matches!(on_write[2], (Some(2), ref a) if matches!(a[..], [FieldAction::Set])));
        assert!(matches!(
            on_write[3],
            (Some(5), ref a) if matches!(a[..], [FieldAction::Toggle, FieldAction::ModifyExternal])
        ));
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
