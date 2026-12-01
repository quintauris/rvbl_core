// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::targets;
use rvbl_model::{interface::Generator, model};
use std::io::Result;
use std::{collections::HashSet, fs::create_dir_all, path::PathBuf};

pub struct CGenerator {}

impl Generator for CGenerator {
    fn generate(&self, machine: &model::machine::Machine) -> Result<()> {
        create_dir_all("include/rvbl/machine")?;
        create_dir_all("source")?;

        targets::machine_header::generate(machine)?;
        targets::configuration_header::generate(machine)?;
        targets::machine_instances_source::generate(machine)?;

        for peripheral in machine
            .peripherals
            .iter()
            .filter_map(|(_, r)| r.dereference().ok())
        {
            targets::peripheral_header::generate(&peripheral, machine)?
        }

        Ok(())
    }

    fn byproducts(&self, machine: &model::machine::Machine) -> Vec<PathBuf> {
        let mut paths: HashSet<String> = [].into();

        paths.insert("include/rvbl/machine/rvbl_machine.h".to_string());
        paths.insert("include/rvbl/machine/rvbl_configuration.h".to_string());
        paths.insert("source/rvbl_machine_instances.c".to_string());

        for peripheral in machine
            .peripherals
            .iter()
            .filter_map(|(_, r)| r.dereference().ok())
        {
            paths.insert(format!("include/rvbl/machine/rvbl_{}.h", peripheral.name));
        }

        return paths.iter().map(|x| PathBuf::from(x)).collect();
    }
}
