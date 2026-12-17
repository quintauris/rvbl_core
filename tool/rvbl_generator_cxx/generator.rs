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
    fn generate(&self, thread_group: (&String, &model::thread_group::ThreadGroup)) -> Result<()> {
        create_dir_all("include/rvbl/machine")?;
        create_dir_all("source")?;

        targets::architecture_header::generate(thread_group)?;
        targets::machine_header::generate(thread_group)?;
        targets::configuration_header::generate(thread_group)?;
        targets::machine_instances_source::generate(thread_group.1)?;

        for peripheral in thread_group
            .1
            .peripherals
            .iter()
            .map(|(k, r)| (k, r.dereference()))
        {
            targets::peripheral_header::generate(peripheral, thread_group.1)?
        }

        Ok(())
    }

    fn byproducts(
        &self,
        thread_group: (&String, &model::thread_group::ThreadGroup),
    ) -> Vec<PathBuf> {
        let mut paths: HashSet<String> = [].into();

        paths.insert("include/rvbl/machine/rvbl_machine.hpp".to_string());
        paths.insert("include/rvbl/machine/rvbl_configuration.hpp".to_string());
        paths.insert(format!("include/rvbl/machine/rvbl_{}.hpp", thread_group.0));
        paths.insert("source/rvbl_machine_instances.cxx".to_string());

        for peripheral_name in thread_group.1.peripherals.keys().chain([thread_group.0]) {
            paths.insert(format!("include/rvbl/machine/rvbl_{}.hpp", peripheral_name));
        }

        return paths.iter().map(|x| PathBuf::from(x)).collect();
    }
}
