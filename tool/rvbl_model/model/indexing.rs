// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use super::{
    Identifier, Vendor, addressable::Addressable, description::Description, machine::Machine,
    peripheral::Peripheral, register::Register,
};
use crate::evaluator::{self, Expression, parse_expression};
use crate::loader::Result;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IndexingList {
    pub name: String,
    pub start: String,
    pub count: String,
    pub stride: Option<String>,
}

impl IndexingList {
    #[allow(unused)]
    pub fn resolve_stride(&self) -> Result<i64> {
        match &self.stride {
            Some(s) => evaluator::parse_expression(&s),
            None => Ok(1),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IndexingDimensionRange {
    pub lower: Expression,
    pub upper: Expression,
}

impl IndexingDimensionRange {
    pub fn iter(&self) -> impl Iterator<Item = i64> {
        if let Ok(a) = parse_expression(&self.lower) {
            if let Ok(b) = parse_expression(&self.upper) {
                return IndexingDimensionRangeIterator {
                    current: a,
                    end: b + 1,
                };
            }
        }

        IndexingDimensionRangeIterator { current: 0, end: 0 }
    }
}

pub struct IndexingDimensionRangeIterator {
    current: i64,
    end: i64,
}

impl Iterator for IndexingDimensionRangeIterator {
    type Item = i64;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current <= self.end {
            let result = self.current;

            self.current += 1;

            Some(result)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = (self.end - self.current) as usize;

        (left, Some(left))
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IndexingDimension {
    pub name: Identifier,
    pub stride: Option<Expression>,
    pub ranges: Vec<IndexingDimensionRange>,
}

impl IndexingDimension {
    #[allow(unused)]
    pub fn resolve_stride(
        &self,
        register: &Register,
        addressable: &Addressable,
        peripheral: &Peripheral,
        machine: &Machine,
    ) -> Result<i64> {
        match &self.stride {
            None => Ok(register.resolve_width(&addressable, &peripheral, &machine)? / 8),
            Some(x) => evaluator::parse_expression(&x),
        }
    }

    pub fn iter_valid_indexes(&self) -> impl Iterator<Item = i64> {
        self.ranges.iter().map(|r| r.iter()).flatten()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Indexing {
    pub description: Option<Description>,
    pub dimensions: Vec<IndexingDimension>,
    pub vendor: Option<Vendor>,
}

pub struct IndexingIterator<'a> {
    indexing: &'a Indexing,
    current: Vec<usize>,
}

impl Iterator for IndexingIterator<'_> {
    type Item = Vec<i64>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut result: Vec<i64> = Vec::new();
        let mut done = true;

        for (dimension, index) in self
            .indexing
            .dimensions
            .iter()
            .zip(self.current.iter_mut())
            .rev()
        {
            if *index < dimension.iter_valid_indexes().count() {
                result.push(dimension.iter_valid_indexes().nth(*index).unwrap());
                *index += 1;
                done = false;
                break;
            } else {
                result.push(dimension.iter_valid_indexes().next().unwrap());
                *index = 0;
            }
        }

        if done {
            None
        } else {
            result.reverse();
            Some(result)
        }
    }
}

impl Indexing {
    pub fn iter_valid_indexes(&self) -> impl Iterator<Item = Vec<i64>> {
        IndexingIterator {
            indexing: self,
            current: self.dimensions.iter().map(|_| 0).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::addressable::{AddressableDefaults, AddressableRegisterDefaults};
    use crate::model::register::{RegisterAccessPolicy, RegisterClass};
    use once_cell::sync::Lazy;
    use std::collections::HashMap;
    use std::vec;

    pub(super) static MACHINE: Lazy<Machine> = Lazy::new(|| Machine {
        name: String::new(),
        meta_model_version: String::new(),
        description: None,
        word_size: 128,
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
    });
    pub(super) static PERIPHERAL: Lazy<Peripheral> = Lazy::new(|| Peripheral {
        name: String::new(),
        description: None,
        instance: Some(String::new()),
        register_size: None,
        base: None,
        declarations: None,
        addressables: HashMap::new(),
        overlappings: None,
        parameters: None,
        vendor: None,
        indexing: None,
        architecture: None,
        license: None,
    });
    pub(super) static ADDRESSABLE: Addressable = Addressable {
        description: None,
        offset: None,
        size: String::new(),
        declarations: None,
        registers: None,
        overlappings: None,
        read: None,
        write: None,
        execute: None,
        attributes: None,
        vendor: None,
        indexing: None,
        default: AddressableDefaults {
            register: AddressableRegisterDefaults {
                class: RegisterClass::MemoryMapped,
                width: None,
                hw_volatile: Some(false),
                access_policy: Some(RegisterAccessPolicy::ReadOnly),
            },
        },
        children: None,
        license: None,
    };
    pub(super) static REGISTER: Register = Register {
        description: None,
        class: None,
        offset: None,
        width: None,
        hw_volatile: None,
        declarations: None,
        values: None,
        fields: None,
        overlappings: None,
        access_policy: None,
        on_reset: None,
        indexing: None,
        vendor: None,
    };

    #[test]
    fn test_indexing_resolve_stride() {
        let machine = &MACHINE;
        let peripheral = &PERIPHERAL;
        let addressable = &ADDRESSABLE;
        let mut register = REGISTER.clone();

        register.indexing = Some(Indexing {
            description: None,
            dimensions: vec![IndexingDimension {
                name: String::from("dim0"),
                stride: Some(String::from("8")),
                ranges: vec![IndexingDimensionRange {
                    lower: "0".into(),
                    upper: "1".into(),
                }],
            }],
            vendor: None,
        });

        match &register.indexing {
            Some(i) => {
                assert_eq!(
                    i.dimensions[0].resolve_stride(&register, &addressable, &peripheral, &machine),
                    Ok(8)
                );
            }
            None => unreachable!(),
        }

        register.indexing = Some(Indexing {
            description: None,
            dimensions: vec![IndexingDimension {
                name: String::from("dim0"),
                stride: None,
                ranges: vec![IndexingDimensionRange {
                    lower: "0".into(),
                    upper: "1".into(),
                }],
            }],
            vendor: None,
        });

        match &register.indexing {
            Some(i) => {
                assert_eq!(
                    i.dimensions[0].resolve_stride(&register, &addressable, &peripheral, &machine),
                    Ok(16)
                );
            }
            None => unreachable!(),
        }
    }

    #[test]
    fn test_indexing_list_resolve_stride() {
        let mut list = IndexingList {
            name: String::from("list0"),
            start: String::from("0"),
            count: String::from("4"),
            stride: None,
        };

        assert_eq!(list.resolve_stride(), Ok(1));

        list.stride = Some(String::from("8"));
        assert_eq!(list.resolve_stride(), Ok(8));

        list.stride = Some(String::from("0x10 * 2"));
        assert_eq!(list.resolve_stride(), Ok(32));
    }
}
