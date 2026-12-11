// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::io::{Result, Write};
use std::path::Path;
use std::writeln;
use std::{fs::File, io::BufWriter};

use rvbl_model::model::description::Described;

pub static INDENT: &str = "    ";

pub fn pragma(writer: &mut BufWriter<File>, content: &str) -> Result<()> {
    writeln!(writer, r#"#pragma {content}"#)?;

    Ok(())
}

pub fn documentation_block(writer: &mut BufWriter<File>, text: &str, indent: usize) -> Result<()> {
    for line in text.split('\n') {
        writeln!(writer, "{}/// {line}", INDENT.repeat(indent))?;
    }

    Ok(())
}

pub fn documentation_block_described(
    writer: &mut BufWriter<File>,
    indent: usize,
    level: usize,
    kind: &str,
    name: &str,
    described: &dyn Described,
) -> Result<()> {
    documentation_block(
        writer,
        &format!("{} {kind} `{name}`", "=".repeat(level)),
        indent,
    )?;

    if let Some(description) = described.resolve_description() {
        documentation_block(writer, &description, indent)?;
    }

    Ok(())
}

pub fn new_line(writer: &mut BufWriter<File>) -> Result<()> {
    writeln!(writer, "")?;

    Ok(())
}

pub fn include(writer: &mut BufWriter<File>, path: &Path) -> Result<()> {
    let x = path.to_str().unwrap();

    writeln!(writer, r#"#include "{x}""#)?;

    Ok(())
}

pub fn namespace_open(writer: &mut BufWriter<File>, id: &str) -> Result<()> {
    writeln!(
        writer,
        r#"namespace {id}
{{"#
    )?;

    Ok(())
}

pub fn namespace_close(writer: &mut BufWriter<File>, id: &str) -> Result<()> {
    writeln!(writer, r#"}} // namespace {id}"#)?;

    Ok(())
}

pub fn constexpr_value(
    writer: &mut BufWriter<File>,
    type_: &str,
    id: &str,
    value: &str,
    indent: usize,
) -> Result<()> {
    writeln!(
        writer,
        r#"{}constexpr {type_} {id} = {value};"#,
        INDENT.repeat(indent)
    )?;

    Ok(())
}

pub fn constexpr_constructor<'a>(
    writer: &mut BufWriter<File>,
    type_: &str,
    parameters: impl Iterator<Item = &'a str>,
    initializers: impl Iterator<Item = &'a str>,
    indent: usize,
) -> Result<()> {
    let mut separator = ":";
    let collected = parameters.collect::<Vec<&str>>();
    documentation_block(
        writer,
        &format!("{} Constructor `{type_}`", "=".repeat(indent + 3),),
        indent,
    )?;

    for parameter in &collected {
        documentation_block(writer, &format!("`{parameter}`:: ",), indent)?;
    }

    writeln!(
        writer,
        "{}constexpr {}({}) noexcept",
        INDENT.repeat(indent),
        type_,
        collected.join(", ")
    )?;

    for initializer in initializers {
        write!(writer, "{}{separator} ", INDENT.repeat(indent + 1))?;
        writeln!(writer, "{initializer}")?;
        separator = ",";
    }

    Ok(())
}

pub fn empty_body(writer: &mut BufWriter<File>, indent: usize) -> Result<()> {
    writeln!(writer, "{}{{", INDENT.repeat(indent))?;
    writeln!(writer, "{}}}", INDENT.repeat(indent))?;
    Ok(())
}

pub fn extern_const_value_declaration(
    writer: &mut BufWriter<File>,
    type_: &str,
    id: &str,
) -> Result<()> {
    writeln!(writer, r#"extern const {type_} {id};"#)?;

    Ok(())
}

pub fn const_value_definition(
    writer: &mut BufWriter<File>,
    type_: &str,
    id: &str,
    value: &str,
) -> Result<()> {
    writeln!(writer, r#"const {type_} {id} = {value};"#)?;

    Ok(())
}

pub fn struct_class_open(
    writer: &mut BufWriter<File>,
    id: &str,
    parent: Option<&str>,
    indent: usize,
) -> Result<()> {
    documentation_block(
        writer,
        &format!("{} Type `{id}`", "=".repeat(indent + 3)),
        indent,
    )?;
    write!(writer, r#"{}struct {id}"#, INDENT.repeat(indent))?;

    if let Some(parent) = parent {
        write!(writer, r#": public {parent}"#)?;
    }

    new_line(writer)?;
    writeln!(writer, "{}{{", INDENT.repeat(indent))?;

    Ok(())
}

pub fn struct_class_close(
    writer: &mut BufWriter<File>,
    instance: Option<&str>,
    indent: usize,
) -> Result<()> {
    write!(writer, "{}}}", INDENT.repeat(indent))?;

    if let Some(instance) = instance {
        new_line(writer)?;
        documentation_block(
            writer,
            &format!("{} Member `{instance}`", "=".repeat(indent + 3)),
            indent,
        )?;
        write!(writer, "{}{instance}", INDENT.repeat(indent))?;
    }

    writeln!(writer, ";")?;

    Ok(())
}

pub fn variable_declaration(
    writer: &mut BufWriter<File>,
    type_: &str,
    name: &str,
    initializer: Option<&str>,
    constant: bool,
    extern_: bool,
    indent: usize,
) -> Result<()> {
    documentation_block(writer, &format!("* `{type_}` `{name}`"), indent)?;
    write!(writer, "{}", INDENT.repeat(indent))?;

    if constant {
        write!(writer, "const ")?;
    }

    if extern_ {
        write!(writer, "extern ")?;
    }

    write!(writer, "{type_} {name}")?;

    if let Some(initializer) = initializer {
        write!(writer, " = {initializer}")?;
    }

    writeln!(writer, ";")?;

    Ok(())
}

pub fn inherited_constructor(writer: &mut BufWriter<File>, id: &str, indent: usize) -> Result<()> {
    writeln!(writer, r#"{}using {id}::{id};"#, INDENT.repeat(indent))?;

    Ok(())
}

pub fn typedef(
    writer: &mut BufWriter<File>,
    aliased: &str,
    alias: &str,
    indent: usize,
) -> Result<()> {
    documentation_block(writer, &format!("=== Type `{alias}`"), indent)?;
    writeln!(
        writer,
        "{}using {alias} = {aliased};",
        INDENT.repeat(indent)
    )?;
    new_line(writer)?;

    Ok(())
}

pub fn machine_compile_parameter(
    writer: &mut BufWriter<File>,
    level: usize,
    id: &str,
    parent: &str,
    parameter_type: &str,
    value: &str,
) -> Result<()> {
    documentation_block(
        writer,
        &format!(
            "{} Constant `{id}`\nLinker symbol for `{parameter_type}` constant `{id}` of `{parent}`.",
            "=".repeat(level)
        ),
        0,
    )?;
    constexpr_value(writer, &format!("rvbl_{parameter_type}_t"), id, value, 0)?;
    new_line(writer)?;

    Ok(())
}

pub fn machine_link_parameter(
    writer: &mut BufWriter<File>,
    level: usize,
    id: &str,
    parent: &str,
    parameter_type: &str,
) -> Result<()> {
    documentation_block(
        writer,
        &format!(
            "{} Constant `{id}`\nLinker symbol for `{parameter_type}` constant `{id}` of `{parent}`.",
            "=".repeat(level)
        ),
        0,
    )?;
    variable_declaration(
        writer,
        &format!("rvbl_{parameter_type}_t"),
        id,
        None,
        true,
        true,
        0,
    )?;
    new_line(writer)?;

    Ok(())
}

pub fn machine_run_parameter(
    writer: &mut BufWriter<File>,
    level: usize,
    id: &str,
    parent: &str,
    parameter_type: &str,
) -> Result<()> {
    documentation_block(
        writer,
        &format!(
            "{} Function `{id}`\nLinker symbol for `{parameter_type}` function `{id}` of `{parent}`.",
            "=".repeat(level)
        ),
        0,
    )?;

    writeln!(writer, "extern rvbl_{parameter_type}_t {id}(void);")?;
    new_line(writer)?;

    Ok(())
}
