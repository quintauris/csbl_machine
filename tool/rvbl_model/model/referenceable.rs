// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::any::Any;
use std::collections::HashSet;
use std::{collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::declaration::Declaration;
use super::instance::Instance;
use super::{Identifier, Override, Resolve};
use crate::loader;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum Referenceable<T> {
    Reference(Instance),
    Inplace(T),
}

impl<T: Clone + DeserializeOwned + Resolve + Override + Any> Referenceable<T> {
    fn lookup(
        instance: &Instance,
        declarations: &Option<HashMap<Identifier, Declaration>>,
        meta_model_search_path: &Option<PathBuf>,
        include_search_path: &PathBuf,
        dependencies: &mut HashSet<PathBuf>,
    ) -> loader::Result<T> {
        let error_unreachable = loader::Error::ValidationError(String::new());

        match declarations
            .iter()
            .flatten()
            .find(|(k, _)| **k == instance.instance_of)
        {
            Some((key, declaration)) => {
                if let Some(path) = &declaration.import {
                    let mut parameters = match &declaration.substitutions {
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
                        &PathBuf::from(&path),
                        meta_model_search_path,
                        include_search_path,
                        &parameters,
                        dependencies,
                    )
                } else if let Some(definition) = &declaration.thread_group {
                    let any: &dyn Any = definition;
                    any.downcast_ref::<T>()
                        .map(|q| q.clone())
                        .ok_or(error_unreachable)
                } else if let Some(definition) = &declaration.peripheral {
                    let any: &dyn Any = definition;
                    any.downcast_ref::<T>()
                        .map(|q| q.clone())
                        .ok_or(error_unreachable)
                } else if let Some(definition) = &declaration.addressable {
                    let any: &dyn Any = definition;
                    any.downcast_ref::<T>()
                        .map(|q| q.clone())
                        .ok_or(error_unreachable)
                } else if let Some(definition) = &declaration.register {
                    let any: &dyn Any = definition;
                    any.downcast_ref::<T>()
                        .map(|q| q.clone())
                        .ok_or(error_unreachable)
                } else if let Some(definition) = &declaration.field {
                    let any: &dyn Any = definition;
                    any.downcast_ref::<T>()
                        .map(|q| q.clone())
                        .ok_or(error_unreachable)
                } else {
                    Err(loader::Error::ValidationError(format!(
                        "Empty declaration {key}.",
                    )))
                }
            }
            None => Err(loader::Error::ValidationError(format!(
                "Declaration \"{}\" not found.",
                instance.instance_of
            ))),
        }
    }

    pub fn resolve(
        &mut self,
        declarations: &Option<HashMap<Identifier, Declaration>>,
        meta_model_search_path: &Option<PathBuf>,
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
                    if let Some(g) = &reference.thread_group {
                        t.override_attributes(&None, &None, &None, &None, &g.thread_count);
                    }

                    if let Some(p) = &reference.peripheral {
                        t.override_attributes(&p.base, &None, &p.indexing, &None, &None);
                    }

                    if let Some(a) = &reference.addressable {
                        t.override_attributes(&None, &a.offset, &a.indexing, &None, &None);
                    }

                    if let Some(r) = &reference.register {
                        t.override_attributes(&None, &r.offset, &r.indexing, &None, &None);
                    }

                    if let Some(f) = &reference.field {
                        t.override_attributes(&None, &None, &None, &f.position, &None);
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
    pub fn dereference(&self) -> &T {
        match self {
            Referenceable::Reference(reference) => {
                panic!("Attempt to dereference unresolved reference.")
            }
            Referenceable::Inplace(value) => value,
        }
    }

    #[allow(unused)]
    pub fn dereference_mut(&mut self) -> &mut T {
        match self {
            Referenceable::Reference(reference) => {
                panic!("Attempt to dereference unresolved reference.")
            }
            Referenceable::Inplace(value) => value,
        }
    }
}
