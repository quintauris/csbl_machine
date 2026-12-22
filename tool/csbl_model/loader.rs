// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use serde::de::DeserializeOwned;
use serde_json::Value as JsonValue;
use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    format, mem,
    path::PathBuf,
};

use crate::model;

#[derive(Debug)]
pub enum Error {
    IoError(std::io::Error),
    EncodingError(std::string::FromUtf8Error),
    JsonError(serde_json::Error),
    ValidationError(String),
    PathError(String),
    EvaluationError(eval::Error),
}

impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::IoError(l0), Self::IoError(r0)) => l0.kind() == r0.kind(),
            (Self::EncodingError(l0), Self::EncodingError(r0)) => l0 == r0,
            (Self::JsonError(l0), Self::JsonError(r0)) => l0.classify() == r0.classify(),
            (Self::ValidationError(l0), Self::ValidationError(r0)) => l0 == r0,
            (Self::PathError(l0), Self::PathError(r0)) => l0 == r0,
            (Self::EvaluationError(l0), Self::EvaluationError(r0)) => l0 == r0,
            _ => false,
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::IoError(error) => error.fmt(f),
            Error::EncodingError(error) => error.fmt(f),
            Error::JsonError(error) => error.fmt(f),
            Error::ValidationError(error) => error.fmt(f),
            Error::PathError(error) => error.fmt(f),
            Error::EvaluationError(error) => error.fmt(f),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn load(path: &PathBuf) -> Result<String> {
    let data = std::fs::read(path).map_err(|e| Error::IoError(e))?;

    Ok(String::from_utf8(data).map_err(|e| Error::EncodingError(e))?)
}

#[cfg(test)]
#[test]
fn test_load() -> Result<()> {
    let valid = load(&PathBuf::from("test/valid.json"))?;
    let not_found = load(&PathBuf::from("test/not_found.json"));

    assert_eq!(
        valid,
        "{\n    \"entry\": [\n        \"there's JSON here\",\n        \"${SUBSTITUTION}\"\n    ]\n}\n"
    );

    assert!(not_found.is_err());
    assert!(matches!(not_found.err().unwrap(), Error::IoError(_)));

    Ok(())
}

pub fn parse(text: &str) -> Result<JsonValue> {
    serde_json::from_str(text).map_err(|e| Error::JsonError(e))
}

#[cfg(test)]
#[test]
fn test_parse() {
    assert!(
        parse(r#"{ "foo": [] }"#).is_ok_and(|j| j.is_object() && j.as_object().unwrap().len() == 1)
    );
    assert!(parse(r#"{ "foo": [] "#).is_err_and(|e| match e {
        Error::JsonError(j) => j.is_eof(),
        _ => false,
    }));
    assert!(parse(r#"{ foo": [] }"#).is_err_and(|e| match e {
        Error::JsonError(j) => j.is_syntax(),
        _ => false,
    }));
}

pub fn preprocess<'a>(
    value: &'a mut JsonValue,
    parameters: &'a HashMap<String, String>,
) -> Result<&'a mut JsonValue> {
    scan(value, parameters)?;

    Ok(value)
}

pub fn validate<'a>(model: &'a JsonValue, meta_model_path: &std::path::PathBuf) -> Result<()> {
    let format_error = |e: jsonschema::ValidationError| {
        Error::ValidationError(format!("{}: {}", e.instance_path, e))
    };
    let meta_model_search_uri = format!(
        "file://{}/",
        meta_model_path
            .parent()
            .ok_or_else(|| Error::PathError(format!(
                "Meta-model path has no parent: {meta_model_path:?}"
            )))?
            .to_str()
            .ok_or_else(|| Error::PathError(format!(
                "Only UTF-8 paths are supported: {meta_model_path:?}"
            )))?
    );
    let meta_model = parse(&load(&meta_model_path)?)?;
    let validator = jsonschema::options()
        .with_base_uri(meta_model_search_uri)
        .build(&meta_model)
        .map_err(format_error)?;

    if validator.is_valid(&model) {
        Ok(())
    } else {
        Err(format_error(validator.iter_errors(&model).nth(0).unwrap()))
    }
}

fn deserialize<T>(model: JsonValue) -> Result<T>
where
    T: DeserializeOwned,
{
    serde_json::from_value(model).map_err(|e| Error::JsonError(e))
}

#[cfg(test)]
#[test]
fn test_preprocess() -> Result<()> {
    let source = load(&PathBuf::from("test/valid.json"))?;
    let string = "foo";
    let mut parsed = parse(&source)?;
    let mut parameters = HashMap::from([(String::from("SUBSTITUTION"), String::from(string))]);
    let preprocessed = preprocess(&mut parsed, &mut parameters);
    let target = preprocessed.unwrap();

    assert!(target.is_object());
    assert!(target["entry"].is_array());
    assert!(target["entry"][0].is_string());
    assert!(target["entry"][1].is_string());
    assert!(target["entry"][1].as_str() == Some(string));

    Ok(())
}

fn scan(value: &mut JsonValue, parameters: &HashMap<String, String>) -> Result<()> {
    if let Some(object) = value.as_object_mut() {
        for (_, v) in object {
            let _ = scan(v, parameters);
        }
    } else if let Some(array) = value.as_array_mut() {
        for i in array {
            let _ = scan(i, parameters);
        }
    } else if let Some(string) = value.as_str() {
        let pattern = regex_static::static_regex!(r"\$\{[A-Z][A-Z0-9_]*\}");
        let values: Vec<&str> = pattern.find_iter(string).map(|m| m.as_str()).collect();

        if !values.is_empty() {
            let mut updated = String::from(string);

            for v in values {
                let key_len = v.len();
                let key = v[2..key_len - 1].to_string();

                if parameters.contains_key(&key) {
                    updated = updated.replace(v, &parameters[&key]);
                }
            }

            mem::swap(value, &mut serde_json::json!(updated));
        }
    }

    Ok(())
}

fn locate_file(path: &PathBuf, search_path: &PathBuf) -> Result<PathBuf> {
    if path.is_relative() {
        let absolute = search_path.join(path);

        if absolute.exists() {
            Ok(absolute)
        } else {
            Err(Error::IoError(std::io::ErrorKind::NotFound.into()))
        }
    } else if path.exists() {
        Ok(path.clone())
    } else {
        Err(Error::IoError(std::io::ErrorKind::NotFound.into()))
    }
}

pub fn load_model<T>(
    input: &PathBuf,
    meta_model_search_path: &Option<PathBuf>,
    include_search_path: &PathBuf,
    parameters: &HashMap<String, String>,
    dependencies: &mut HashSet<PathBuf>,
) -> Result<T>
where
    T: DeserializeOwned + model::Resolve,
{
    let input_path = locate_file(input, include_search_path)?;
    let model_data = load(&input_path)?;
    let mut model = parse(&model_data)?;

    preprocess(&mut model, parameters)?;

    if let Some(meta_model_search_path) = meta_model_search_path {
        let type_name = std::any::type_name::<T>().split("::").last().unwrap();
        let schema_file_name = format!("{}.schema.json", type_name.to_lowercase());
        let meta_model_path = meta_model_search_path.join(schema_file_name);

        validate(&model, &meta_model_path)?;
    }

    match deserialize::<T>(model) {
        Ok(mut result) => {
            match result.resolve(meta_model_search_path, include_search_path, dependencies) {
                Ok(_) => {
                    dependencies.insert(input_path.clone());
                    Ok(result)
                }
                Err(e) => Err(e),
            }
        }
        Err(e) => Err(e),
    }
}
