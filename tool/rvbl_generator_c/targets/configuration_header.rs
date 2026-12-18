// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::templates;
use rvbl_model::evaluator::parse_expression_option;
use rvbl_model::model;
use rvbl_model::model::parameter::ParameterStage;
use std::fs::File;
use std::io::{BufWriter, Error, ErrorKind, Result, Write};
use std::path::Path;

pub fn generate(thread_group: (&String, &model::thread_group::ThreadGroup)) -> Result<()> {
    let file = File::create("include/rvbl/machine/rvbl_configuration.h").unwrap();
    let mut writer = BufWriter::new(file);

    templates::header_guard_begin(
        &mut writer,
        format!("configuration_{}", thread_group.0).as_str(),
    )?;
    templates::new_line(&mut writer)?;

    templates::documentation_block(
        &mut writer,
        format!(
            "= Configuration of machine {} =\nQuintauris GmbH\n:toc: left",
            thread_group.0
        )
        .as_str(),
    )?;
    templates::new_line(&mut writer)?;

    templates::include(&mut writer, Path::new("rvbl/type/rvbl_types.h"))?;
    templates::new_line(&mut writer)?;

    for (name, parameter) in thread_group.1.parameters.iter() {
        match parameter.stage {
            ParameterStage::Compile => templates::machine_compile_parameter(
                &mut writer,
                "=".repeat(2).as_str(),
                name.as_str(),
                thread_group.0.as_str(),
                format!("{:?}", parameter.class).to_lowercase().as_str(),
                parse_expression_option(&parameter.value)
                    .map_err(|_| Error::from(ErrorKind::InvalidData))?
                    .to_string()
                    .as_str(),
            )?,
            ParameterStage::Link => templates::machine_link_parameter(
                &mut writer,
                "=".repeat(2).as_str(),
                name.as_str(),
                thread_group.0.as_str(),
                format!("{:?}", parameter.class).to_lowercase().as_str(),
            )?,
            ParameterStage::Run => templates::machine_run_parameter(
                &mut writer,
                "=".repeat(2).as_str(),
                name.as_str(),
                thread_group.0.as_str(),
                &format!("{:?}", parameter.class).to_lowercase().as_str(),
            )?,
        }
    }

    templates::new_line(&mut writer)?;
    templates::header_guard_end(&mut writer, thread_group.0.as_str())?;

    writer.flush()?;

    Ok(())
}
