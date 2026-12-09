// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::{collections::HashMap, path::PathBuf};

use clap::Parser;

#[derive(Parser)]
pub struct Arguments {
    #[command(subcommand)]
    pub commands: Commands,

    /// Path to input model
    #[arg(short, long)]
    pub input: PathBuf,

    /// Search path for imports
    #[arg(short, long)]
    pub search_path: PathBuf,

    /// Path to meta model, omit to disable validation
    #[arg(short, long)]
    pub meta_model: Option<PathBuf>,

    /// Model parameter in NAME=VALUE form, can be used multiple times
    #[arg(short, long)]
    pub parameter: Vec<String>,
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub enum Commands {
    /// Output model dependencies
    Dependencies,
    /// Output model selector index
    Selectors,
    /// Output full model tree
    Dump,
}

pub fn parse_parameters(arguments: &Arguments) -> HashMap<String, String> {
    let parameter_parser = |s: &String| {
        let mut i = s.splitn(2, "=");

        (
            i.next().unwrap().to_string(),
            i.next().unwrap_or("").to_string(),
        )
    };

    arguments.parameter.iter().map(parameter_parser).collect()
}
