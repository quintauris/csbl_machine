// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use argument::{Arguments, Commands};
use clap::Parser;
use log::error;
use model::machine::Machine;
use std::{collections::HashSet, path::PathBuf, process::ExitCode};

use crate::model::{Visit, VisitCursor, Visitor};

mod argument;
mod evaluator;
mod interface;
mod loader;
mod model;

struct SelectorsVisitor {}

impl SelectorsVisitor {
    fn dump(category: &str, cursor: &model::VisitCursor) -> bool {
        println!("{category}: {}", cursor.selector().to_string_lossy());
        true
    }
}

impl Visitor for SelectorsVisitor {
    fn thread_group(&self, cursor: &model::VisitCursor) -> bool {
        SelectorsVisitor::dump("Thrg", cursor)
    }

    fn peripheral(&self, cursor: &model::VisitCursor) -> bool {
        SelectorsVisitor::dump("Perp", cursor)
    }

    fn addressable(&self, cursor: &model::VisitCursor) -> bool {
        SelectorsVisitor::dump("Addr", cursor)
    }

    fn register(&self, cursor: &model::VisitCursor) -> bool {
        SelectorsVisitor::dump("Regt", cursor)
    }

    fn field(&self, cursor: &model::VisitCursor) -> bool {
        SelectorsVisitor::dump("Fild", cursor)
    }
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    let mut dependencies: HashSet<PathBuf> = [].into();
    let mut parameters = argument::parse_parameters(&arguments);
    let canonical_meta_model_path = match &arguments.meta_model {
        Some(path) => path.canonicalize().ok(),
        None => None,
    };
    let canonical_search_path = arguments.search_path.canonicalize().unwrap_or_default();

    colog::init();

    match loader::load_model::<Machine>(
        &arguments.input,
        &canonical_meta_model_path,
        &canonical_search_path,
        &mut parameters,
        &mut dependencies,
    ) {
        Ok(machine) => {
            match arguments.commands {
                Commands::Dependencies => {
                    println!(
                        "{}",
                        dependencies
                            .iter()
                            .map(|x| x.to_string_lossy().to_string())
                            .collect::<Vec<String>>()
                            .join(";")
                    );
                }
                Commands::Selectors => {
                    machine.visit_with_cursor(&SelectorsVisitor {}, &mut VisitCursor::default());
                }
                Commands::Dump => {
                    println!("{:#?}", machine);
                }
            }

            ExitCode::from(0)
        }
        Err(error) => {
            error!("Unable to load {:?}: {error}", arguments.input);
            ExitCode::from(1)
        }
    }
}
