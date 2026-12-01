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

pub struct Iar {}

impl MemoryLayoutTemplate for Iar {
    fn open(&self, _: &mut BufWriter<File>) -> Result<()> {
        Ok(())
    }

    fn entry(
        &self,
        writer: &mut BufWriter<File>,
        region: (&String, &model::addressable::Addressable),
    ) -> Result<()> {
        writeln!(
            writer,
            "define region {} = Mem:[from {:#010x} size {:#010x}];",
            &region.0,
            parse_expression_option(&region.1.offset),
            parse_expression(&region.1.size)
        )?;

        Ok(())
    }

    fn close(&self, _: &mut BufWriter<File>) -> Result<()> {
        Ok(())
    }
}
