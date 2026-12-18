// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::fs::File;
use std::io::{BufWriter, Error, ErrorKind, Result, Write};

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
        let offset = parse_expression_option(&region.1.offset)
            .map_err(|_| Error::from(ErrorKind::InvalidData))?;
        let size =
            parse_expression(&region.1.size).map_err(|_| Error::from(ErrorKind::InvalidData))?;

        writeln!(
            writer,
            "{}({}{}{}) : ORIGIN = {:#010x}, LENGTH = {:#010x}",
            &region.0,
            Gnu::attribute(&region.1.read, 'r', true),
            Gnu::attribute(&region.1.write, 'w', true),
            Gnu::attribute(&region.1.execute, 'x', false),
            offset,
            size
        )?;

        Ok(())
    }

    fn close(&self, writer: &mut BufWriter<File>) -> Result<()> {
        writeln!(writer, "}}")?;

        Ok(())
    }
}
