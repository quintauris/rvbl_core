// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

mod generator;
mod targets;
mod templates;

use clap::Parser;
use log::error;
use rvbl_common::argument;
use rvbl_model::{
    loader,
    model::{
        peripheral::Peripheral,
        thread_group::{
            ThreadGroup, ThreadGroupArchitecture, ThreadGroupEndianness, ThreadGroupInstructionSet,
        },
    },
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    process::ExitCode,
};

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

    match loader::load_model::<Peripheral>(
        &arguments.input,
        &canonical_meta_model_path,
        &canonical_search_path,
        &mut parameters,
        &mut dependencies,
    ) {
        Ok(peripheral) => {
            let generator = generator::AsciiDocGenerator::default();
            let thread_group = ThreadGroup {
                architecture: ThreadGroupArchitecture {
                    instruction_set: ThreadGroupInstructionSet::RV32I,
                    extensions: vec![],
                    endianness: ThreadGroupEndianness::Little,
                    addressables: HashMap::new(),
                },
                description: None,
                word_size: 32,
                max_transfer_size: None,
                thread_count: Some(1),
                declarations: None,
                memory_map: HashMap::new(),
                peripherals: HashMap::new(),
                overlappings: None,
                reset_types: None,
                mappings: None,
                parameters: HashMap::new(),
                vendor: None,
                license: None,
            };

            match targets::peripheral::generate(&generator, &peripheral, &thread_group) {
                Ok(_) => ExitCode::from(0),
                Err(error) => {
                    error!("Generation failed: {error}");
                    ExitCode::from(1)
                }
            }
        }
        Err(error) => {
            error!("Unable to load {:?}: {error}", arguments.input);
            ExitCode::from(1)
        }
    }
}
