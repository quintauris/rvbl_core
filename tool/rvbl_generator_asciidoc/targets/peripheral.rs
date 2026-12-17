// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::generator::AsciiDocGenerator;
use crate::templates;

use rvbl_model::model::{self, description::Described};

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Result};

pub fn generate_peripheral(
    generator: &AsciiDocGenerator,
    peripheral: &model::peripheral::Peripheral,
    thread_group: &model::thread_group::ThreadGroup,
    writer: &mut BufWriter<File>,
) -> Result<()> {
    templates::section(
        writer,
        2,
        format!("Peripheral {}", peripheral.name).as_str(),
    )?;
    templates::paragraph_optional(writer, &peripheral.resolve_description())?;
    templates::new_line(writer)?;

    if !peripheral.addressables.is_empty() {
        generator.addressables(
            &peripheral
                .addressables
                .iter()
                .map(|(k, r)| (k.clone(), r.dereference().clone()))
                .collect::<HashMap<String, model::addressable::Addressable>>(),
            peripheral,
            thread_group,
            writer,
            3,
        )?;
    }

    if peripheral.parameters.is_some() {
        templates::section(writer, 3, "Parameters")?;
        generator.parameters(&peripheral.parameters.as_ref().unwrap(), writer, 3)?;
    }

    Ok(())
}

#[allow(unused)]
pub fn generate(
    generator: &AsciiDocGenerator,
    peripheral: &model::peripheral::Peripheral,
    thread_group: &model::thread_group::ThreadGroup,
) -> Result<()> {
    let file = File::create("model.adoc")?;
    let mut writer = BufWriter::new(file);

    generate_peripheral(generator, peripheral, thread_group, &mut writer)
}
