// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::templates;
use rvbl_model::evaluator::parse_expression_option;
use rvbl_model::model;
use std::fs::File;
use std::io::{BufWriter, Result, Write};
use std::path::Path;

pub fn generate(thread_group: &model::thread_group::ThreadGroup) -> Result<()> {
    let file = File::create("source/rvbl_machine_instances.cxx").unwrap();
    let mut writer = BufWriter::new(file);

    templates::include(&mut writer, Path::new("rvbl/machine/rvbl_machine.hpp"))?;
    templates::new_line(&mut writer)?;

    templates::namespace_open(&mut writer, "rvbl")?;
    templates::namespace_open(&mut writer, "machine")?;
    templates::new_line(&mut writer)?;

    for (instance, peripheral) in thread_group
        .peripherals
        .iter()
        .map(|(k, r)| (k, r.dereference()))
    {
        let type_ = &peripheral.name;
        let address_map = peripheral
            .addressables
            .iter()
            .map(|(_, r)| r.dereference())
            .map(|a| format!("{{ {:#x}, 0 }}", a.resolve_offset(peripheral).unwrap_or(0)));
        let parameters = peripheral
            .parameters
            .iter()
            .flatten()
            .map(|(_, p)| format!("{}", parse_expression_option(&p.value).unwrap_or(0)));

        templates::const_value_definition(
            &mut writer,
            type_,
            &format!("{type_}_{instance}"),
            &format!(
                "{{ {{ {} }}, {{ {} }} }}",
                address_map.collect::<Vec<String>>().join(", "),
                parameters.collect::<Vec<String>>().join(", ")
            ),
        )?;
    }

    templates::new_line(&mut writer)?;

    templates::namespace_close(&mut writer, "machine")?;
    templates::namespace_close(&mut writer, "rvbl")?;

    writer.flush()?;

    Ok(())
}
