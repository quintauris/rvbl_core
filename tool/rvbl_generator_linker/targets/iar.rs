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
        let offset = parse_expression_option(&region.1.offset)
            .map_err(|_| Error::from(ErrorKind::InvalidData))?;
        let size =
            parse_expression(&region.1.size).map_err(|_| Error::from(ErrorKind::InvalidData))?;

        writeln!(
            writer,
            "define region {} = Mem:[from {:#010x} size {:#010x}];",
            &region.0, offset, size
        )?;

        Ok(())
    }

    fn close(&self, _: &mut BufWriter<File>) -> Result<()> {
        Ok(())
    }
}
