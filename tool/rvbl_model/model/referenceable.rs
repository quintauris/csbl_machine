// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::collections::HashSet;
use std::{collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::declaration::Declaration;
use super::instance::Instance;
use super::{Identifier, Override, Resolve};
use crate::{evaluator::parse_expression, loader};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum Referenceable<T> {
    Reference(Instance),
    Inplace(T),
}

impl<T: Clone + DeserializeOwned + Resolve + Override> Referenceable<T> {
    fn lookup(
        instance: &Instance,
        declarations: &Option<HashMap<Identifier, Declaration>>,
        meta_model_search_path: &PathBuf,
        include_search_path: &PathBuf,
        dependencies: &mut HashSet<PathBuf>,
    ) -> loader::Result<T> {
        let error_unsupported = Err(loader::Error::ValidationError(format!(
            "In-line declarations are not yet supported.",
        )));
        match declarations
            .iter()
            .flatten()
            .find(|(k, _)| **k == instance.instance_of)
        {
            Some((_, import)) => {
                if let Some(file) = &import.file {
                    let mut parameters = match &import.substitutions {
                        Some(s) => s.clone(),
                        None => HashMap::new(),
                    };

                    match &instance.substitutions {
                        Some(s) => {
                            parameters.extend(s.into_iter().map(|(k, v)| (k.clone(), v.clone())));
                        }
                        None => {}
                    }

                    loader::load_model::<T>(
                        &PathBuf::from(&file),
                        meta_model_search_path,
                        include_search_path,
                        &parameters,
                        dependencies,
                    )
                } else {
                    error_unsupported
                }
            }
            None => Err(loader::Error::ValidationError(format!(
                "Import \"{}\" not found.",
                instance.instance_of
            ))),
        }
    }

    pub fn resolve(
        &mut self,
        declarations: &Option<HashMap<Identifier, Declaration>>,
        meta_model_search_path: &PathBuf,
        include_search_path: &PathBuf,
        dependencies: &mut HashSet<PathBuf>,
    ) -> loader::Result<()> {
        match self {
            Referenceable::Reference(reference) => match Referenceable::<T>::lookup(
                reference,
                declarations,
                meta_model_search_path,
                include_search_path,
                dependencies,
            ) {
                Ok(mut t) => {
                    if let Some(p) = &reference.peripheral {
                        t.override_attributes(&p.base, &None, &p.indexing, &None);
                    }

                    if let Some(r) = &reference.register {
                        t.override_attributes(&None, &r.offset, &r.indexing, &None);
                    }

                    if let Some(f) = &reference.field {
                        let position = match &f.position {
                            Some(p) => Some(parse_expression(&p)?),
                            None => None,
                        };

                        t.override_attributes(&None, &None, &None, &position);
                    }

                    *self = Referenceable::<T>::Inplace(t);
                    Ok(())
                }
                Err(e) => Err(e),
            },
            Referenceable::Inplace(_) => Ok(()),
        }
    }

    #[allow(unused)]
    pub fn dereference(&self) -> loader::Result<&T> {
        match self {
            Referenceable::Reference(reference) => Err(loader::Error::ValidationError(
                String::from(format!("Broken reference: {}", reference.instance_of)),
            )),
            Referenceable::Inplace(value) => Ok(value),
        }
    }

    #[allow(unused)]
    pub fn dereference_mut(&mut self) -> loader::Result<&mut T> {
        match self {
            Referenceable::Reference(reference) => Err(loader::Error::ValidationError(
                String::from(format!("Broken reference: {}", reference.instance_of)),
            )),
            Referenceable::Inplace(value) => Ok(value),
        }
    }
}
