// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::targets;
use rvbl_model::{interface::Generator, model};
use std::io::Result;
use std::{collections::HashSet, fs::create_dir_all, path::PathBuf};

pub struct CGenerator {}

impl Generator for CGenerator {
    fn generate(&self, thread_group: (&String, &model::thread_group::ThreadGroup)) -> Result<()> {
        create_dir_all("include/rvbl/machine")?;
        create_dir_all("source")?;

        targets::machine_header::generate(thread_group)?;
        targets::architecture_header::generate(thread_group)?;
        targets::configuration_header::generate(thread_group)?;
        targets::machine_instances_source::generate(thread_group.1)?;

        for peripheral in thread_group
            .1
            .peripherals
            .iter()
            .map(|(_, r)| r.dereference())
        {
            targets::peripheral_header::generate(&peripheral, thread_group.1)?
        }

        Ok(())
    }

    fn byproducts(
        &self,
        thread_group: (&String, &model::thread_group::ThreadGroup),
    ) -> Vec<PathBuf> {
        let mut paths: HashSet<String> = [].into();

        paths.insert("include/rvbl/machine/rvbl_machine.h".to_string());
        paths.insert("include/rvbl/machine/rvbl_configuration.h".to_string());
        paths.insert(format!("include/rvbl/machine/rvbl_{}.h", thread_group.0));
        paths.insert("source/rvbl_machine_instances.c".to_string());

        for peripheral in thread_group
            .1
            .peripherals
            .iter()
            .map(|(_, r)| r.dereference())
        {
            paths.insert(format!("include/rvbl/machine/rvbl_{}.h", peripheral.name));
        }

        return paths.iter().map(|x| PathBuf::from(x)).collect();
    }
}
