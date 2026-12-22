// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use super::{
    Identifier, Vendor, addressable::Addressable, description::Description, peripheral::Peripheral,
    register::Register,
};
use crate::evaluator::{self, Expression, parse_expression};
use crate::loader::Result;
use crate::model::thread_group::ThreadGroup;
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
        thread_group: &ThreadGroup,
    ) -> Result<i64> {
        match &self.stride {
            None => Ok(register.resolve_width(&addressable, &peripheral, &thread_group)? / 8),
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
