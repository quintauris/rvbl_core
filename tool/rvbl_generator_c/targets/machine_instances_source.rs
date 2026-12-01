// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::templates;
use rvbl_model::evaluator::parse_expression;
use rvbl_model::model;
use std::format;
use std::fs::File;
use std::io::{BufWriter, Result, Write};
use std::path::Path;

const DEFAULT_PARAMETER_VALUE: &'static str = "0";

pub fn generate(machine: &model::machine::Machine) -> Result<()> {
    let file = File::create("source/rvbl_machine_instances.c").unwrap();
    let mut writer = BufWriter::new(file);

    templates::include(&mut writer, Path::new("rvbl/machine/rvbl_machine.h"))?;
    templates::new_line(&mut writer)?;

    for peripheral in machine
        .peripherals
        .iter()
        .filter_map(|(_, r)| r.dereference().ok())
    {
        let type_ = &peripheral.name;
        let default_instance = String::from("<unnamed instace>");
        let instance = peripheral.instance.as_ref().unwrap_or(&default_instance);
        let mut initializers = peripheral
            .addressables
            .iter()
            .filter_map(|(k, r)| match r.dereference() {
                Ok(a) => Some((k, a)),
                Err(_) => None,
            })
            .map(|(_, x)| x.resolve_offset(&peripheral))
            .collect::<Vec<i64>>();

        if peripheral.parameters.is_some() {
            initializers.extend(
                peripheral
                    .parameters
                    .as_ref()
                    .unwrap()
                    .iter()
                    .map(|(_, x)| {
                        parse_expression(
                            &x.value
                                .as_ref()
                                .unwrap_or(&DEFAULT_PARAMETER_VALUE.to_string()),
                        )
                    }),
            );
        }

        let strings = initializers
            .iter()
            .map(|x| format!("0x{:08x}", x))
            .collect::<Vec<String>>();

        templates::const_struct_definition(
            &mut writer,
            format!("rvbl_{type_}_t").as_str(),
            format!("rvbl_{type_}_instance_{instance}").as_str(),
            &strings.iter().map(|x| x.as_str()).collect(),
        )?;
    }

    writer.flush()?;

    Ok(())
}
