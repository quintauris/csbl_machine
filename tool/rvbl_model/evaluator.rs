// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::loader::{Error, Result};
use eval;

pub type Expression = String;

fn parse_number(text: &str) -> Result<i64> {
    let mut radix = 10;
    let mut first = 0;
    let mut last = text.len();
    let multiplier: i64 = match text.chars().last().unwrap() {
        'K' => {
            last -= 1;
            1024
        }
        'M' => {
            last -= 1;
            1024 * 1024
        }
        'G' => {
            last -= 1;
            1024 * 1024 * 1024
        }
        'k' => {
            last -= 1;
            1000
        }
        'm' => {
            last -= 1;
            1000 * 1000
        }
        'g' => {
            last -= 1;
            1000 * 1000 * 1000
        }
        _ => 1,
    };

    if text.starts_with("0x") {
        radix = 16;
        first = 2;
    }

    if text.starts_with("0b") {
        radix = 2;
        first = 2;
    }

    match i64::from_str_radix(&text[first..last], radix) {
        Ok(x) => Ok(x * multiplier),
        Err(_) => Err(Error::EvaluationError(eval::Error::ExpectedNumber)),
    }
}

#[cfg(test)]
#[test]
fn test_parse_number() {
    assert_eq!(parse_number("212"), Ok(212));
    assert_eq!(parse_number("3K"), Ok(3 * 1024));
    assert_eq!(parse_number("0xFFFF"), Ok(65535));
    assert_eq!(parse_number("0b0101"), Ok(5));
}

pub fn parse_expression(text: &Expression) -> Result<i64> {
    let pattern = regex_static::static_regex!(r"((0x[\dA-F]+)|(0b[01]+)|\d+)[KMGkmg]?");
    let values: Vec<&str> = pattern.find_iter(text).map(|m| m.as_str()).collect();
    let mut updated = String::from(text);

    for value in values {
        let parsed = parse_number(value)?;

        updated = updated.replace(value, parsed.to_string().as_str());
    }

    match eval::eval(&updated) {
        Ok(x) => {
            if x.is_i64() {
                Ok(x.as_i64().unwrap())
            } else if x.is_f64() {
                Ok(x.as_f64().unwrap().floor() as i64)
            } else {
                Err(Error::EvaluationError(eval::Error::Custom(format!(
                    "Expression result from '{}' not convertible to integer",
                    text
                ))))
            }
        }
        Err(e) => Err(Error::EvaluationError(e)),
    }
}

#[cfg(test)]
#[test]
fn test_parse_expression_add_sub() {
    assert_eq!(
        parse_expression(&Expression::from("1m + 16K + 0x5A32 + 21")),
        Ok((1000 * 1000) + (16 * 1024) + 0x5A32 + 21)
    );
}

#[cfg(test)]
#[test]
fn test_parse_expression_mul_div() {
    assert_eq!(
        parse_expression(&Expression::from("16K * 32 / 16")),
        Ok((16 * 1024) * 32 / 16)
    );
}

#[cfg(test)]
#[test]
fn test_parse_expression_mod() {
    assert_eq!(parse_expression(&Expression::from("16K % 4")), Ok(0));
    assert_eq!(parse_expression(&Expression::from("8 % 3")), Ok(2));
}

#[cfg(test)]
#[test]
fn test_parse_expression_builtin() {
    assert_eq!(parse_expression(&Expression::from("min(10, 8, 2)")), Ok(2));
    assert_eq!(
        parse_expression(&Expression::from("max(10, 8, 32)")),
        Ok(32)
    );
}

#[cfg(test)]
#[test]
fn test_parse_expression_decimal() {
    assert_eq!(parse_expression(&Expression::from("3.5 + 1.5")), Ok(5));
    assert_eq!(parse_expression(&Expression::from("3.6 + 1.5")), Ok(5));
    assert_eq!(parse_expression(&Expression::from("3.9 + 1.9")), Ok(5));
}

#[cfg(test)]
#[test]
fn test_parse_expression_binary() {
    assert_eq!(parse_expression(&Expression::from("0b010 + 0b100")), Ok(6));
}

#[allow(unused)]
pub fn parse_expression_option(text: &Option<Expression>) -> Result<i64> {
    match text {
        Some(x) => parse_expression(x),
        None => Ok(0),
    }
}
