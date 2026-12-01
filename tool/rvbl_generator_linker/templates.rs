// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::fs::File;
use std::io::{BufWriter, Result};

use rvbl_model::model;

pub trait MemoryLayoutTemplate {
    fn open(&self, writer: &mut BufWriter<File>) -> Result<()>;
    fn entry(
        &self,
        writer: &mut BufWriter<File>,
        region: (&String, &model::addressable::Addressable),
    ) -> Result<()>;
    fn close(&self, writer: &mut BufWriter<File>) -> Result<()>;
}
