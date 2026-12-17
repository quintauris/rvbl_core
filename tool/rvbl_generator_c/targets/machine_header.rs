// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::templates;
use rvbl_model::evaluator::{parse_expression, parse_expression_option};
use rvbl_model::model;
use rvbl_model::model::peripheral::Peripheral;
use std::collections::{HashMap, HashSet};
use std::format;
use std::fs::File;
use std::io::{BufWriter, Result, Write};
use std::path::Path;

pub fn generate(thread_group: (&String, &model::thread_group::ThreadGroup)) -> Result<()> {
    let file = File::create("include/rvbl/machine/rvbl_machine.h").unwrap();
    let mut writer = BufWriter::new(file);
    let peripheral_types: HashSet<String> = thread_group
        .1
        .peripherals
        .iter()
        .map(|(_, r)| r.dereference().name.clone())
        .chain([thread_group.0.clone()])
        .into_iter()
        .collect::<HashSet<String>>();
    let peripheral = Peripheral {
        name: thread_group.0.clone(),
        base: None,
        description: None,
        instance: Some(String::from("0")),
        register_size: None,
        declarations: None,
        addressables: HashMap::new(),
        overlappings: None,
        parameters: None,
        vendor: None,
        indexing: None,
        license: None,
    };

    templates::header_guard_begin(&mut writer, thread_group.0.as_str())?;
    templates::documentation_block(
        &mut writer,
        format!(
            "= Machine {} =\nQuintauris GmbH\n:toc: left",
            thread_group.0
        )
        .as_str(),
    )?;
    templates::new_line(&mut writer)?;

    templates::include(&mut writer, Path::new("rvbl_configuration.h"))?;
    templates::new_line(&mut writer)?;
    templates::new_line(&mut writer)?;

    for (key, addressable) in thread_group
        .1
        .memory_map
        .iter()
        .map(|(k, r)| (k, r.dereference()))
    {
        let offset = parse_expression_option(&addressable.offset)
            .map_err(|_| Error::from(ErrorKind::InvalidData))?;
        let size =
            parse_expression(&addressable.size).map_err(|_| Error::from(ErrorKind::InvalidData))?;

        templates::define(
            &mut writer,
            &format!("rvbl_memory_region_{}_base", &key),
            &format!("0x{:x}", parse_expression_option(&addressable.offset)),
        )?;
        templates::define(
            &mut writer,
            &format!("rvbl_memory_region_{}_size", &key),
            &format!("{}", parse_expression(&addressable.size)),
        )?;
    }

    templates::new_line(&mut writer)?;

    for peripheral_type in peripheral_types.iter() {
        templates::documentation_block(
            &mut writer,
            format!("include::rvbl_{peripheral_type}.adoc[]").as_str(),
        )?;
        templates::include(
            &mut writer,
            Path::new(format!("rvbl_{peripheral_type}.h").as_str()),
        )?;
    }

    templates::include(&mut writer, Path::new("rvbl/hardware/rvbl_hardware.h"))?;

    templates::new_line(&mut writer)?;

    for peripheral in thread_group
        .1
        .peripherals
        .iter()
        .map(|(_, r)| r.dereference())
        .chain([&peripheral])
    {
        let default_instance = String::from("<unnamed instace>");
        let type_ = &peripheral.name;
        let instance = peripheral.instance.as_ref().unwrap_or(&default_instance);

        templates::extern_const_struct_declaration(
            &mut writer,
            format!("rvbl_{type_}_t",).as_str(),
            format!("rvbl_{type_}_instance_{instance}").as_str(),
        )?;
    }

    templates::header_guard_end(&mut writer, thread_group.0.as_str())?;

    writer.flush()?;

    Ok(())
}
