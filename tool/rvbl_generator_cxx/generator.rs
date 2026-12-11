// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use rvbl_model::{interface::Generator, model};
use std::collections::HashSet;
use std::format;
use std::fs::create_dir_all;
use std::io::Result;
use std::path::PathBuf;

use crate::targets;

pub struct CxxGenerator {}

impl Generator for CxxGenerator {
    fn generate(&self, machine: &model::machine::Machine) -> Result<()> {
        create_dir_all("include/rvbl/machine")?;
        create_dir_all("source")?;

        targets::machine_header::generate(machine)?;
        targets::configuration_header::generate(machine)?;
        targets::machine_instances_source::generate(machine)?;

        for peripheral in machine
            .peripherals
            .iter()
            .map(|(k, r)| (k, r.dereference()))
        {
            targets::peripheral_header::generate(peripheral, machine)?
        }

        Ok(())
    }

    fn byproducts(&self, machine: &model::machine::Machine) -> Vec<PathBuf> {
        let mut paths: HashSet<String> = [].into();

        paths.insert("include/rvbl/machine/rvbl_machine.hpp".to_string());
        paths.insert("include/rvbl/machine/rvbl_configuration.hpp".to_string());
        paths.insert("source/rvbl_machine_instances.cxx".to_string());

        for peripheral_name in machine.peripherals.keys() {
            paths.insert(format!("include/rvbl/machine/rvbl_{}.hpp", peripheral_name));
        }

        return paths.iter().map(|x| PathBuf::from(x)).collect();
    }
}
