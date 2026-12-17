// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::templates;
use rvbl_model::evaluator::{parse_expression, parse_expression_option};
use rvbl_model::model;
use rvbl_model::model::peripheral::Peripheral;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufWriter, ErrorKind, Result, Write};
use std::path::Path;

pub fn generate(thread_group: (&String, &model::thread_group::ThreadGroup)) -> Result<()> {
    let file = File::create("include/rvbl/machine/rvbl_machine.hpp").unwrap();
    let mut writer = BufWriter::new(file);
    let peripheral_types: HashSet<String> = thread_group
        .1
        .peripherals
        .iter()
        .map(|(_, r)| r.dereference().name.clone())
        .chain([thread_group.0.clone()])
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

    templates::pragma(&mut writer, "once")?;
    templates::new_line(&mut writer)?;

    templates::documentation_block(
        &mut writer,
        format!("= Machine {}\nQuintauris GmbH\n:toc: left", thread_group.0).as_str(),
        0,
    )?;
    templates::new_line(&mut writer)?;

    templates::include(&mut writer, Path::new("rvbl/hardware/rvbl_hardware.hpp"))?;
    templates::include(&mut writer, Path::new("rvbl_configuration.hpp"))?;

    for peripheral_type in peripheral_types.iter() {
        templates::documentation_block(
            &mut writer,
            format!("include::rvbl_{peripheral_type}.adoc[]").as_str(),
            0,
        )?;
        templates::include(
            &mut writer,
            Path::new(format!("rvbl_{peripheral_type}.hpp").as_str()),
        )?;
    }

    templates::new_line(&mut writer)?;

    templates::namespace_open(&mut writer, "rvbl")?;
    templates::namespace_open(&mut writer, "machine")?;
    templates::new_line(&mut writer)?;
    templates::namespace_open(&mut writer, "memory_map")?;

    for (name, addressable) in thread_group
        .1
        .memory_map
        .iter()
        .map(|(k, r)| (k, r.dereference()))
    {
        templates::documentation_block_described(
            &mut writer,
            1,
            2,
            "Addressable",
            name,
            addressable,
        )?;
        templates::constexpr_value(
            &mut writer,
            "Addressable",
            &name,
            &format!(
                "{{0x{:08x}, {}}}",
                parse_expression_option(&addressable.offset).map_err(|_| ErrorKind::InvalidData)?,
                parse_expression(&addressable.size).map_err(|_| ErrorKind::InvalidData)?
            ),
            1,
        )?;
    }

    templates::namespace_close(&mut writer, "address_map")?;

    templates::new_line(&mut writer)?;

    for (instance, peripheral) in thread_group
        .1
        .peripherals
        .iter()
        .map(|(k, r)| (k, r.dereference()))
        .chain([(&String::from("0"), &peripheral)].into_iter())
    {
        templates::extern_const_value_declaration(
            &mut writer,
            &peripheral.name,
            &format!("{}_{}", peripheral.name, instance),
        )?;
    }

    templates::new_line(&mut writer)?;
    templates::namespace_close(&mut writer, "machine")?;
    templates::namespace_close(&mut writer, "rvbl")?;

    writer.flush()?;

    Ok(())
}
