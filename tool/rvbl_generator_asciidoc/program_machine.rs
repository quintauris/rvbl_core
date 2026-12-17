// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

mod generator;
mod targets;
mod templates;

use clap::Parser;
use log::error;
use rvbl_common::argument;
use rvbl_model::{interface::Generator, loader, model::machine::Machine};
use std::{collections::HashSet, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let arguments = argument::Arguments::parse();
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
            let generator = generator::AsciiDocGenerator::default();

            for (_, thread_group) in machine
                .thread_groups
                .iter()
                .map(|(k, r)| (k, r.dereference()))
            {
                if arguments.dry_run {
                    println!(
                        "{}",
                        generator
                            .byproducts((&arguments.thread_group, &thread_group))
                            .iter()
                            .map(|x| x.to_str().unwrap())
                            .collect::<Vec<&str>>()
                            .join(";")
                    );
                } else {
                    return match generator.generate((&arguments.thread_group, &thread_group)) {
                        Ok(_) => ExitCode::from(0),
                        Err(error) => {
                            error!("Generation failed: {error}");
                            ExitCode::from(1)
                        }
                    };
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
