// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Result, Write};
use std::path::PathBuf;

use rvbl_model::interface::Generator;
use rvbl_model::model::{self, description::Described};

use crate::templates;

pub struct AsciiDocGenerator {
    addressables_header: Vec<&'static str>,
    parameters_header: Vec<&'static str>,
    values_header: Vec<&'static str>,
    default: String,
}

impl Default for AsciiDocGenerator {
    fn default() -> Self {
        AsciiDocGenerator {
            addressables_header: vec!["Addressable", "Base", "Size"],
            parameters_header: vec!["Parameter", "Stage", "Type", "Value", "Description"],
            values_header: vec!["Value Name", "Value"],
            default: String::from("_"),
        }
    }
}

impl AsciiDocGenerator {
    fn addressables(
        self: &AsciiDocGenerator,
        addressables: &HashMap<String, model::addressable::Addressable>,
        peripheral: &model::peripheral::Peripheral,
        machine: &model::machine::Machine,
        writer: &mut BufWriter<File>,
        level: usize,
    ) -> Result<()> {
        templates::table_header(writer, &self.addressables_header)?;

        for (name, addressable) in addressables {
            let cells = vec![
                name.as_str(),
                match &addressable.offset {
                    Some(o) => &o,
                    None => "<undefined>",
                },
                addressable.size.as_str(),
            ];

            templates::table_row(writer, &cells)?;
        }

        templates::table_footer(writer)?;

        for (name, addressable) in addressables {
            if addressable.description.is_some() || addressable.registers.is_some() {
                templates::section(writer, level, format!("Addressable {}", name).as_str())?;
                templates::paragraph_optional(writer, &addressable.resolve_description())?;
                templates::new_line(writer)?;

                if let Some(registers) = &addressable.registers {
                    self.registers(
                        registers,
                        addressable,
                        peripheral,
                        machine,
                        writer,
                        level + 1,
                    )?;
                }
            }
        }

        Ok(())
    }

    fn parameters(
        self: &AsciiDocGenerator,
        parameters: &HashMap<String, model::parameter::Parameter>,
        writer: &mut BufWriter<File>,
        _level: usize,
    ) -> Result<()> {
        templates::table_header(writer, &self.parameters_header)?;

        for (name, parameter) in parameters.iter() {
            let description = parameter
                .resolve_description()
                .unwrap_or(self.default.clone());
            let cells = vec![
                name.as_str(),
                parameter.stage.as_str(),
                parameter.class.as_str(),
                parameter.value.as_ref().unwrap_or(&self.default).as_str(),
                description.as_str(),
            ];

            templates::table_row(writer, &cells)?;
        }

        templates::table_footer(writer)?;

        Ok(())
    }

    fn values(
        self: &AsciiDocGenerator,
        values: &HashMap<String, model::value::Value>,
        writer: &mut BufWriter<File>,
        _level: usize,
    ) -> Result<()> {
        templates::table_header(writer, &self.values_header)?;

        for (name, value) in values {
            let cells = vec![name.as_str(), value.value.as_str()];

            templates::table_row(writer, &cells)?;
        }

        templates::table_footer(writer)?;

        Ok(())
    }

    fn registers(
        self: &AsciiDocGenerator,
        registers: &HashMap<String, model::referenceable::Referenceable<model::register::Register>>,
        addressable: &model::addressable::Addressable,
        peripheral: &model::peripheral::Peripheral,
        machine: &model::machine::Machine,
        writer: &mut BufWriter<File>,
        level: usize,
    ) -> Result<()> {
        for (name, register) in registers.iter().filter_map(|(k, r)| match r.dereference() {
            Ok(a) => Some((k.clone(), a.clone())),
            Err(_) => None,
        }) {
            templates::section(writer, level, format!("Register {}", name).as_str())?;
            templates::paragraph_optional(writer, &register.resolve_description())?;
            templates::horizontal_list(
                writer,
                &vec![
                    (
                        "Type",
                        &format!("{:?}", register.resolve_class(addressable)),
                    ),
                    (
                        "Offset",
                        match &register.offset {
                            Some(s) => &s,
                            None => "0",
                        },
                    ),
                    (
                        "Width (bits)",
                        register
                            .resolve_width(addressable, peripheral, machine)
                            .to_string()
                            .as_str(),
                    ),
                    (
                        "Indexed",
                        match register.indexing {
                            Some(_) => "Yes",
                            None => "No",
                        },
                    ),
                ],
            )?;

            if let Some(indexing) = &register.indexing {
                let dimension = indexing.dimensions.iter().next().unwrap();

                templates::horizontal_list(
                    writer,
                    &vec![
                        (
                            "Lower bound",
                            dimension.ranges.first().unwrap().lower.as_str(),
                        ),
                        (
                            "Upper bound",
                            dimension.ranges.first().unwrap().upper.as_str(),
                        ),
                        (
                            "Stride",
                            dimension
                                .resolve_stride(&register, addressable, peripheral, machine)
                                .to_string()
                                .as_str(),
                        ),
                    ],
                )?;
            }

            templates::new_line(writer)?;

            if register.values.is_some() {
                self.values(register.values.as_ref().unwrap(), writer, level + 1)?;
            }
            templates::new_line(writer)?;

            if register.fields.is_some() {
                for (name, field) in
                    register
                        .fields
                        .iter()
                        .flatten()
                        .filter_map(|(k, r)| match r.dereference() {
                            Ok(a) => Some((k.clone(), a.clone())),
                            Err(_) => None,
                        })
                {
                    templates::section(writer, level + 1, format!("Field {}", name).as_str())?;
                    templates::paragraph_optional(writer, &field.resolve_description())?;
                    templates::horizontal_list(
                        writer,
                        &vec![
                            (
                                "Position (bits)",
                                field
                                    .resolve_position(&register, addressable, peripheral, machine)
                                    .to_string()
                                    .as_str(),
                            ),
                            (
                                "Length (bits)",
                                field
                                    .resolve_length(&register, addressable, peripheral, machine)
                                    .to_string()
                                    .as_str(),
                            ),
                        ],
                    )?;
                    templates::new_line(writer)?;

                    if field.values.is_some() {
                        self.values(field.values.as_ref().unwrap(), writer, level + 2)?;
                        templates::new_line(writer)?;
                    }
                }
            }
        }

        Ok(())
    }

    fn peripheral(
        self: &AsciiDocGenerator,
        peripheral: &model::peripheral::Peripheral,
        machine: &model::machine::Machine,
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
            self.addressables(
                &peripheral
                    .addressables
                    .iter()
                    .filter_map(|(k, r)| match r.dereference() {
                        Ok(a) => Some((k.clone(), a.clone())),
                        Err(_) => None,
                    })
                    .map(|a| a.clone())
                    .collect::<HashMap<String, model::addressable::Addressable>>(),
                peripheral,
                machine,
                writer,
                3,
            )?;
        }

        if peripheral.parameters.is_some() {
            templates::section(writer, 3, "Parameters")?;
            self.parameters(&peripheral.parameters.as_ref().unwrap(), writer, 3)?;
        }

        Ok(())
    }

    #[allow(unused)]
    pub fn generate_peripheral(
        &self,
        peripheral: &model::peripheral::Peripheral,
        machine: &model::machine::Machine,
    ) -> Result<()> {
        let file = File::create("model.adoc")?;
        let mut writer = BufWriter::new(file);

        self.peripheral(peripheral, machine, &mut writer)
    }

    #[allow(unused)]
    pub fn generate_register_set(
        &self,
        registers: &HashMap<String, model::referenceable::Referenceable<model::register::Register>>,
        addressable: &model::addressable::Addressable,
        peripheral: &model::peripheral::Peripheral,
        machine: &model::machine::Machine,
    ) -> Result<()> {
        let file = File::create("model.adoc")?;
        let mut writer = BufWriter::new(file);

        self.registers(registers, addressable, peripheral, machine, &mut writer, 1)
    }
}

impl Generator for AsciiDocGenerator {
    fn generate(&self, machine: &model::machine::Machine) -> Result<()> {
        let file = File::create("model.adoc").unwrap();
        let mut writer = BufWriter::new(file);

        templates::section(&mut writer, 1, format!("Machine {}", machine.name).as_str())?;

        templates::paragraph(&mut writer, &r"Quintauris GmbH".to_string())?;
        templates::new_line(&mut writer)?;

        templates::paragraph_optional(&mut writer, &machine.resolve_description())?;
        templates::new_line(&mut writer)?;

        for peripheral in machine
            .peripherals
            .iter()
            .filter_map(|(_, r)| r.dereference().ok())
        {
            self.peripheral(&peripheral, machine, &mut writer)?;
        }

        if !machine.parameters.is_empty() {
            templates::section(&mut writer, 2, "Parameters")?;
            self.parameters(&machine.parameters, &mut writer, 2)?;
        }

        writer.flush()?;

        Ok(())
    }

    fn byproducts(&self, _machine: &model::machine::Machine) -> Vec<PathBuf> {
        return vec![PathBuf::from("model.adoc")];
    }
}
