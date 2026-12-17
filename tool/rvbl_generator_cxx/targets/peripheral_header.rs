// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use crate::templates::{self};
use rvbl_model::model;
use std::fs::File;
use std::io::{BufWriter, ErrorKind, Result, Write};
use std::path::Path;

pub fn generate(
    peripheral: (&String, &model::peripheral::Peripheral),
    thread_group: &model::thread_group::ThreadGroup,
) -> Result<()> {
    let file = File::create(format!(
        "include/rvbl/machine/rvbl_{}.hpp",
        peripheral.1.name
    ))?;
    let mut writer = BufWriter::new(file);
    let mut initializers = peripheral
        .1
        .addressables
        .keys()
        .map(|m| ("rvbl_uword_t".to_string(), format!("{}_region_address", m)))
        .collect::<Vec<(String, String)>>();

    templates::pragma(&mut writer, "once")?;
    templates::new_line(&mut writer)?;
    templates::include(&mut writer, Path::new("stdint.h"))?;
    templates::include(&mut writer, Path::new("rvbl/hardware/rvbl_hardware.hpp"))?;
    templates::new_line(&mut writer)?;

    initializers.extend(peripheral.1.parameters.iter().flatten().map(|(k, p)| {
        (
            format!("rvbl_{:?}_t", p.class).to_lowercase(),
            format!("{}_parameter", k),
        )
    }));

    templates::namespace_open(&mut writer, "rvbl")?;
    templates::namespace_open(&mut writer, "machine")?;
    templates::new_line(&mut writer)?;

    templates::documentation_block_described(
        &mut writer,
        0,
        2,
        "Peripheral",
        &peripheral.1.name,
        peripheral.1,
    )?;
    templates::new_line(&mut writer)?;
    templates::struct_class_open(&mut writer, &peripheral.1.name, Some("Peripheral"), 0)?;
    templates::new_line(&mut writer)?;

    address_map(peripheral, &mut writer)?;
    parameters(peripheral, &mut writer)?;

    for (name, a) in peripheral
        .1
        .addressables
        .iter()
        .map(|(k, r)| (k, r.dereference()))
    {
        addressable((name, a), peripheral, thread_group, &mut writer)?;
    }

    templates::constexpr_constructor(
        &mut writer,
        &peripheral.1.name,
        [
            "const AddressMap& address_map",
            "const Parameters& parameters",
        ]
        .into_iter(),
        [
            "Peripheral()",
            "address_map(address_map)",
            "parameters(parameters)",
        ]
        .into_iter()
        .chain(
            peripheral
                .1
                .addressables
                .keys()
                .map(|k| format!("{k}(address_map.{k})"))
                .collect::<Vec<String>>()
                .iter()
                .map(|s| s.as_str()),
        ),
        1,
    )?;
    templates::empty_body(&mut writer, 1)?;

    templates::struct_class_close(&mut writer, None, 0)?;
    templates::new_line(&mut writer)?;
    templates::namespace_close(&mut writer, "machine")?;
    templates::namespace_close(&mut writer, "rvbl")?;

    templates::new_line(&mut writer)?;
    writer.flush()?;

    Ok(())
}

fn address_map(
    peripheral: (&String, &model::peripheral::Peripheral),
    writer: &mut BufWriter<File>,
) -> Result<()> {
    templates::struct_class_open(writer, "AddressMap", None, 1)?;

    for name in peripheral.1.addressables.keys() {
        templates::variable_declaration(writer, "Addressable", name, None, false, false, 2)?;
    }

    templates::struct_class_close(writer, Some("const address_map"), 1)?;
    templates::new_line(writer)?;

    Ok(())
}

fn parameters(
    peripheral: (&String, &model::peripheral::Peripheral),
    writer: &mut BufWriter<File>,
) -> Result<()> {
    templates::struct_class_open(writer, "Parameters", None, 1)?;

    for (name, parameter) in peripheral.1.parameters.iter().flatten() {
        templates::variable_declaration(
            writer,
            &format!("{:?}_t", parameter.class).to_lowercase(),
            name,
            None,
            false,
            false,
            2,
        )?;
    }

    templates::struct_class_close(writer, Some("const parameters"), 1)?;
    templates::new_line(writer)?;

    Ok(())
}

fn addressable(
    addressable: (&String, &model::addressable::Addressable),
    peripheral: (&String, &model::peripheral::Peripheral),
    thread_group: &model::thread_group::ThreadGroup,
    writer: &mut BufWriter<File>,
) -> Result<()> {
    templates::documentation_block_described(
        writer,
        1,
        3,
        "Addressable",
        addressable.0,
        addressable.1,
    )?;
    templates::new_line(writer)?;
    templates::struct_class_open(writer, &addressable.0, Some("Addressable"), 1)?;
    templates::constexpr_constructor(
        writer,
        &addressable.0,
        ["const Addressable addressable"].into_iter(),
        ["Addressable(addressable)"].into_iter(),
        2,
    )?;
    templates::empty_body(writer, 2)?;
    templates::new_line(writer)?;

    for (name, r) in addressable
        .1
        .registers
        .iter()
        .flatten()
        .map(|(k, r)| (k, r.dereference()))
    {
        register(
            (name, r),
            (addressable.0, addressable.1),
            peripheral,
            thread_group,
            writer,
        )?
    }

    templates::struct_class_close(writer, Some(&format!("const {}", addressable.0)), 1)?;
    templates::new_line(writer)?;
    Ok(())
}

fn register(
    register: (&String, &model::register::Register),
    addressable: (&String, &model::addressable::Addressable),
    peripheral: (&String, &model::peripheral::Peripheral),
    thread_group: &model::thread_group::ThreadGroup,
    writer: &mut BufWriter<File>,
) -> Result<()> {
    let class = format!(
        "{}<rvbl_uint{}_t, {:#x}>",
        match register.1.resolve_class(addressable.1) {
            model::register::RegisterClass::MemoryMapped => "MemoryMappedRegister",
            model::register::RegisterClass::ControlStatus => "RiscvControlStatusRegister",
        },
        register
            .1
            .resolve_width(addressable.1, peripheral.1, thread_group)
            .map_err(|_| ErrorKind::InvalidData)?,
        register
            .1
            .resolve_address(addressable.1, peripheral.1)
            .map_err(|_| ErrorKind::InvalidData)?
    );

    templates::documentation_block_described(writer, 2, 5, "Register", register.0, register.1)?;
    templates::new_line(writer)?;
    templates::struct_class_open(writer, &format!("{}_register", register.0), Some(&class), 2)?;
    templates::typedef(writer, &class, "register_type", 3)?;
    templates::inherited_constructor(writer, "register_type", 3)?;
    templates::new_line(writer)?;

    for (name, f) in register.1.fields.iter().map(|(k, r)| (k, r.dereference())) {
        field(
            (name, f),
            register,
            addressable,
            peripheral,
            thread_group,
            writer,
        )?;
    }

    templates::struct_class_close(writer, Some(&format!("const {} = {{}}", register.0)), 2)?;
    templates::new_line(writer)?;

    Ok(())
}

fn field(
    field: (&String, &model::field::Field),
    register: (&String, &model::register::Register),
    addressable: (&String, &model::addressable::Addressable),
    peripheral: (&String, &model::peripheral::Peripheral),
    thread_group: &model::thread_group::ThreadGroup,
    writer: &mut BufWriter<File>,
) -> Result<()> {
    templates::documentation_block_described(writer, 3, 6, "Field", register.0, register.1)?;
    templates::new_line(writer)?;

    templates::variable_declaration(
        writer,
        &format!(
            "LoadStoreField<rvbl_uint{}_t, register_type>",
            register
                .1
                .resolve_width(addressable.1, peripheral.1, thread_group)
                .unwrap_or(0)
        ),
        field.0,
        Some(&format!(
            "{{*this, {}, {}}}",
            field
                .1
                .resolve_position(register.1, addressable.1, peripheral.1, thread_group)
                .unwrap_or(0),
            field
                .1
                .resolve_length(register.1, addressable.1, peripheral.1, thread_group)
                .unwrap_or(0)
        )),
        true,
        false,
        3,
    )?;

    templates::new_line(writer)?;

    Ok(())
}
