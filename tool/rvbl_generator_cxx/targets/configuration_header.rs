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
    let file = File::create("include/rvbl/machine/rvbl_configuration.hpp").unwrap();
    let mut writer = BufWriter::new(file);

    templates::pragma(&mut writer, "once")?;
    templates::new_line(&mut writer)?;

    templates::documentation_block(
        &mut writer,
        format!(
            "= Configuration of thread group {} =\nQuintauris GmbH\n:toc: left",
            thread_group.0
        )
        .as_str(),
        0,
    )?;
    templates::new_line(&mut writer)?;

    templates::include(&mut writer, Path::new("stdint.h"))?;
    templates::new_line(&mut writer)?;

    templates::namespace_open(&mut writer, "rvbl")?;
    templates::namespace_open(&mut writer, "machine")?;
    templates::namespace_open(&mut writer, "configuration")?;
    templates::new_line(&mut writer)?;

    for (name, parameter) in thread_group.1.parameters.iter() {
        match parameter.stage {
            ParameterStage::Compile => templates::machine_compile_parameter(
                &mut writer,
                2,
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
                2,
                name.as_str(),
                thread_group.0.as_str(),
                format!("{:?}", parameter.class).to_lowercase().as_str(),
            )?,
            ParameterStage::Run => templates::machine_run_parameter(
                &mut writer,
                2,
                name.as_str(),
                thread_group.0.as_str(),
                &format!("{:?}", parameter.class).to_lowercase().as_str(),
            )?,
        }
    }

    templates::namespace_close(&mut writer, "configuration")?;
    templates::namespace_close(&mut writer, "machine")?;
    templates::namespace_close(&mut writer, "rvbl")?;

    writer.flush()?;

    Ok(())
}
