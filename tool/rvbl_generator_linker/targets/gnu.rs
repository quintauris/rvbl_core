// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::fs::File;
use std::io::{BufWriter, Result, Write};

use rvbl_model::{
    evaluator::{parse_expression, parse_expression_option},
    model,
};

use crate::templates::MemoryLayoutTemplate;

pub struct Gnu {}

impl Gnu {
    fn attribute(value: &Option<bool>, letter: char, default: bool) -> String {
        match value {
            Some(b) => match b {
                true => letter.to_string(),
                false => String::from(""),
            },
            None => match default {
                true => letter.to_string(),
                false => String::from(""),
            },
        }
    }
}

impl MemoryLayoutTemplate for Gnu {
    fn open(&self, writer: &mut BufWriter<File>) -> Result<()> {
        writeln!(writer, "MEMORY {{")?;

        Ok(())
    }

    fn entry(
        &self,
        writer: &mut BufWriter<File>,
        region: (&String, &model::addressable::Addressable),
    ) -> Result<()> {
        writeln!(
            writer,
            "{}({}{}{}) : ORIGIN = {:#010x}, LENGTH = {:#010x}",
            &region.0,
            Gnu::attribute(&region.1.read, 'r', true),
            Gnu::attribute(&region.1.write, 'w', true),
            Gnu::attribute(&region.1.execute, 'x', false),
            parse_expression_option(&region.1.offset),
            parse_expression(&region.1.size)
        )?;

        Ok(())
    }

    fn close(&self, writer: &mut BufWriter<File>) -> Result<()> {
        writeln!(writer, "}}")?;

        Ok(())
    }
}
