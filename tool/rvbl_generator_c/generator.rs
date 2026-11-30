// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::templates;
use rvbl_model::evaluator::{parse_expression, parse_expression_option};
use rvbl_model::{interface::Generator, model};
use std::collections::HashSet;
use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Result, Write};
use std::path::{Path, PathBuf};
use std::{format, vec};

const DEFAULT_PARAMETER_VALUE: &'static str = "0";

fn machine_header(machine: &model::machine::Machine) -> Result<()> {
    let file = File::create("include/rvbl/machine/rvbl_machine.h").unwrap();
    let mut writer = BufWriter::new(file);
    let peripheral_types: HashSet<String> = machine
        .peripherals
        .iter()
        .filter_map(|(_, r)| r.dereference().ok())
        .map(|p| p.name.clone())
        .collect::<HashSet<String>>();

    templates::header_guard_begin(&mut writer, machine.name.as_str())?;
    templates::documentation_block(
        &mut writer,
        format!("= Machine {} =\nQuintauris GmbH\n:toc: left", machine.name).as_str(),
    )?;
    templates::new_line(&mut writer)?;

    templates::include(&mut writer, Path::new("rvbl_configuration.h"))?;
    templates::new_line(&mut writer)?;
    templates::new_line(&mut writer)?;

    for (key, addressable) in machine
        .memory_map
        .iter()
        .filter_map(|(k, r)| match r.dereference() {
            Ok(a) => Some((k, a)),
            Err(_) => None,
        })
    {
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

    for peripheral in machine
        .peripherals
        .iter()
        .filter_map(|(_, r)| r.dereference().ok())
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

    templates::header_guard_end(&mut writer, machine.name.as_str())?;

    writer.flush()?;

    Ok(())
}

fn configuration_header(machine: &model::machine::Machine) -> Result<()> {
    let file = File::create("include/rvbl/machine/rvbl_configuration.h").unwrap();
    let mut writer = BufWriter::new(file);

    templates::header_guard_begin(
        &mut writer,
        format!("configuration_{}", machine.name).as_str(),
    )?;
    templates::new_line(&mut writer)?;

    templates::documentation_block(
        &mut writer,
        format!(
            "= Configuration of machine {} =\nQuintauris GmbH\n:toc: left",
            machine.name
        )
        .as_str(),
    )?;
    templates::new_line(&mut writer)?;

    templates::include(&mut writer, Path::new("rvbl/type/rvbl_types.h"))?;
    templates::new_line(&mut writer)?;

    for (name, parameter) in machine.parameters.iter() {
        match parameter.stage.as_str() {
            "compile" => templates::machine_compile_parameter(
                &mut writer,
                "=".repeat(2).as_str(),
                name.as_str(),
                machine.name.as_str(),
                parameter.class.as_str(),
                parse_expression_option(&parameter.value)
                    .to_string()
                    .as_str(),
            )?,
            "link" => templates::machine_link_parameter(
                &mut writer,
                "=".repeat(2).as_str(),
                name.as_str(),
                machine.name.as_str(),
                parameter.class.as_str(),
            )?,
            "run" => templates::machine_run_parameter(
                &mut writer,
                "=".repeat(2).as_str(),
                name.as_str(),
                machine.name.as_str(),
                parameter.class.as_str(),
            )?,
            _ => (),
        }
    }

    templates::new_line(&mut writer)?;
    templates::header_guard_end(&mut writer, machine.name.as_str())?;

    writer.flush()?;

    Ok(())
}

fn machine_instances_source(machine: &model::machine::Machine) -> Result<()> {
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

fn peripheral_header_register(
    register: (&String, &model::register::Register),
    addressable: (&String, &model::addressable::Addressable),
    peripheral: &model::peripheral::Peripheral,
    peripheral_type: &String,
    machine: &model::machine::Machine,
    mut writer: &mut BufWriter<File>,
) -> Result<()> {
    let mut bit_fields: Vec<(String, String, u32, u32)> = vec![];
    let register_integer_type = format!(
        "rvbl_uint{}_t",
        register.1.resolve_width(addressable.1, peripheral, machine)
    );
    let mut register_internal_type = register_integer_type.clone();
    let mut register_internal_type_prefix = String::new();
    let register_namespace = format!("rvbl_{}_{}_{}", peripheral.name, addressable.0, register.0);
    let register_type = format!("{register_namespace}_t");
    let register_width = register.1.resolve_width(addressable.1, peripheral, machine);

    let mut indexing_lower_bound: i64 = 0;
    let mut indexing_upper_bound = String::from("0");
    let mut indexing_stride: i64 = (register_width / 8).into();

    if let Some(indexing) = &register.1.indexing {
        let dimension = indexing.dimensions.iter().next().unwrap();

        indexing_lower_bound = parse_expression(&dimension.ranges.first().unwrap().lower);
        indexing_upper_bound = dimension.ranges.first().unwrap().upper.clone();
        indexing_stride = match &dimension.stride {
            Some(stride) => parse_expression(&stride),
            None => indexing_stride,
        }
    }

    templates::documentation_block(
        &mut writer,
        format!("=== Register `{}`", register.0).as_str(),
    )?;
    templates::new_line(&mut writer)?;

    if register.1.values.is_some() {
        register_internal_type = format!("{register_namespace}_values_t");
        register_internal_type_prefix = String::from("enum");
        templates::enumeration(
            &mut writer,
            "=".repeat(4).as_str(),
            &register_internal_type,
            &format!("{register_namespace}_values"),
            &register
                .1
                .values
                .as_ref()
                .unwrap()
                .iter()
                .map(|(k, v)| (k.as_str(), v.value.as_str()))
                .collect::<Vec<(&str, &str)>>(),
        )?;
    }

    if let Some(fields) = &register.1.fields {
        for (name, field) in fields.iter().filter_map(|(k, r)| match r.dereference() {
            Ok(a) => Some((k.clone(), a.clone())),
            Err(_) => None,
        }) {
            let mut field_type = register_internal_type.clone();
            let mut field_type_prefix = register_internal_type_prefix.clone();
            let field_length = field.resolve_length(register.1, addressable.1, peripheral, machine);
            let field_position =
                field.resolve_position(register.1, addressable.1, peripheral, machine);
            let field_namespace = format!("{register_namespace}_{}", name);

            if field.values.is_some() {
                field_type = format!("{field_namespace}_t");
                field_type_prefix = String::from("enum");

                templates::enumeration(
                    &mut writer,
                    "=".repeat(4).as_str(),
                    &field_type,
                    &format!("{field_namespace}_values"),
                    &field
                        .values
                        .as_ref()
                        .unwrap()
                        .iter()
                        .map(|(k, v)| (k.as_str(), v.value.as_str()))
                        .collect::<Vec<(&str, &str)>>(),
                )?;
            }

            bit_fields.push((
                format!("{field_type_prefix} {field_type}"),
                name.clone(),
                field_position,
                field_length,
            ));
        }

        bit_fields.sort_by(|a, b| a.2.cmp(&b.2));

        {
            let mut bit_fields_with_unused: Vec<(String, String, u32, u32)> = vec![];
            let mut i = 0;

            if let Some(first) = bit_fields.first()
                && first.2 > 0
            {
                bit_fields_with_unused.push((
                    String::from("rvbl_uword_t"),
                    format!("unused_{i}"),
                    0,
                    first.2,
                ));
                i += 1;
            }

            for pair in bit_fields.windows(2) {
                if let Some(a) = pair.first()
                    && let Some(b) = pair.last()
                {
                    let a_end = a.2 + a.3;
                    let b_begin = b.2;
                    bit_fields_with_unused.push(a.clone());

                    if a_end < b_begin {
                        bit_fields_with_unused.push((
                            String::from("rvbl_uword_t"),
                            format!("unused_{i}"),
                            a_end,
                            b_begin - a_end,
                        ));
                        i += 1;
                    }
                }
            }

            if let Some(last) = bit_fields.last() {
                bit_fields_with_unused.push(last.clone());

                if last.2 + last.3 < register_width {
                    bit_fields_with_unused.push((
                        String::from("rvbl_uword_t"),
                        format!("unused_{i}"),
                        last.2 + last.3,
                        register_width - (last.2 + last.3),
                    ));
                }
            }

            bit_fields = bit_fields_with_unused;
        }

        templates::bitfield(
            writer,
            &format!("{register_namespace}_fields_t"),
            &bit_fields
                .iter()
                .map(|f| (f.0.as_str(), f.1.as_str(), f.3))
                .collect(),
        )?;

        register_internal_type = format!("{register_namespace}_union_t");
        register_internal_type_prefix = String::from("union");

        templates::union(
            writer,
            &register_internal_type,
            &vec![
                (&format!("struct {register_namespace}_fields_t"), "f"),
                (&register_integer_type, "w"),
                (&register_integer_type, "s"),
            ],
        )?;
    }

    templates::typedef(
        writer,
        &format!("{register_internal_type_prefix} {register_internal_type}"),
        &register_type,
    )?;

    match register.1.resolve_class(addressable.1) {
        model::register::RegisterClass::MemoryMapped => templates::memory_mapped_register(
            &mut writer,
            "=".repeat(4).as_str(),
            &peripheral.name,
            &peripheral_type,
            &addressable.0,
            &register.0,
            &register_type,
            match &register.1.offset {
                Some(s) => s,
                None => "0",
            },
            register.1.fields.is_some(),
            indexing_lower_bound,
            &indexing_upper_bound,
            indexing_stride,
        ),
        model::register::RegisterClass::ControlStatus => templates::control_status_register(
            &mut writer,
            "=".repeat(4).as_str(),
            &peripheral.name,
            &peripheral_type,
            &addressable.0,
            &register.0,
            &register_type,
            match &register.1.offset {
                Some(s) => s,
                None => "0",
            },
            register.1.fields.is_some(),
            indexing_lower_bound,
            &indexing_upper_bound,
            indexing_stride,
        ),
    }?;

    templates::new_line(&mut writer)?;

    Ok(())
}

fn peripheral_header(
    peripheral: &model::peripheral::Peripheral,
    machine: &model::machine::Machine,
) -> Result<()> {
    let peripheral_type = format!("rvbl_{}_t", peripheral.name);
    let file = File::create(format!("include/rvbl/machine/rvbl_{}.h", peripheral.name)).unwrap();
    let mut writer = BufWriter::new(file);
    let mut initializers = peripheral
        .addressables
        .iter()
        .filter_map(|(k, r)| match r.dereference() {
            Ok(a) => Some((k, a)),
            Err(_) => None,
        })
        .map(|m| {
            (
                "rvbl_uword_t".to_string(),
                format!("{}_region_address", m.0),
            )
        })
        .collect::<Vec<(String, String)>>();

    templates::header_guard_begin(
        &mut writer,
        format!("rvbl_device_{}", &peripheral.name).as_str(),
    )?;
    templates::new_line(&mut writer)?;

    templates::include(&mut writer, Path::new("rvbl/type/rvbl_types.h"))?;
    templates::new_line(&mut writer)?;

    templates::documentation_block(
        &mut writer,
        format!("== Device `{}`", peripheral.name).as_str(),
    )?;
    templates::new_line(&mut writer)?;

    if peripheral.parameters.is_some() {
        initializers.extend(
            peripheral
                .parameters
                .as_ref()
                .unwrap()
                .iter()
                .map(|(k, p)| (format!("rvbl_{}_t", p.class), format!("{}_parameter", k))),
        );
    }

    templates::structure(
        &mut writer,
        peripheral_type.as_str(),
        &initializers
            .iter()
            .map(|s| (s.0.as_str(), s.1.as_str()))
            .collect::<Vec<(&str, &str)>>(),
    )?;

    for addressable in peripheral
        .addressables
        .iter()
        .filter_map(|(k, r)| match r.dereference() {
            Ok(a) => Some((k, a)),
            Err(_) => None,
        })
    {
        if addressable.1.registers.is_some() {
            for (name, register) in addressable
                .1
                .registers
                .iter()
                .flatten()
                .filter_map(|(k, r)| match r.dereference() {
                    Ok(a) => Some((k, a)),
                    Err(_) => None,
                })
            {
                match register.resolve_class(addressable.1) {
                    model::register::RegisterClass::MemoryMapped => peripheral_header_register(
                        (name, register),
                        addressable,
                        peripheral,
                        &peripheral_type,
                        machine,
                        &mut writer,
                    ),
                    model::register::RegisterClass::ControlStatus => peripheral_header_register(
                        (name, register),
                        addressable,
                        peripheral,
                        &peripheral_type,
                        machine,
                        &mut writer,
                    ),
                }?
            }
        }
    }

    templates::new_line(&mut writer)?;
    templates::header_guard_end(
        &mut writer,
        format!("rvbl_device_{}", &peripheral.name).as_str(),
    )?;

    writer.flush()?;

    Ok(())
}

pub struct CGenerator {}

impl Generator for CGenerator {
    fn generate(&self, machine: &model::machine::Machine) -> Result<()> {
        create_dir_all("include/rvbl/machine")?;
        create_dir_all("source")?;

        machine_header(machine)?;
        configuration_header(machine)?;
        machine_instances_source(machine)?;

        for peripheral in machine
            .peripherals
            .iter()
            .filter_map(|(_, r)| r.dereference().ok())
        {
            peripheral_header(&peripheral, machine)?
        }

        Ok(())
    }

    fn byproducts(&self, machine: &model::machine::Machine) -> Vec<PathBuf> {
        let mut paths: HashSet<String> = [].into();

        paths.insert("include/rvbl/machine/rvbl_machine.h".to_string());
        paths.insert("include/rvbl/machine/rvbl_configuration.h".to_string());
        paths.insert("source/rvbl_machine_instances.c".to_string());

        for peripheral in machine
            .peripherals
            .iter()
            .filter_map(|(_, r)| r.dereference().ok())
        {
            paths.insert(format!("include/rvbl/machine/rvbl_{}.h", peripheral.name));
        }

        return paths.iter().map(|x| PathBuf::from(x)).collect();
    }
}
