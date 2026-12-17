// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use rvbl_model::model::{peripheral::Peripheral, thread_group::ThreadGroup};
use std::io::Result;

pub fn generate(thread_group: (&String, &ThreadGroup)) -> Result<()> {
    let peripheral = Peripheral {
        name: thread_group.0.clone(),
        base: None,
        description: None,
        instance: None,
        register_size: Some(thread_group.1.word_size),
        declarations: None,
        addressables: thread_group.1.architecture.addressables.clone(),
        overlappings: None,
        parameters: None,
        vendor: None,
        indexing: None,
        license: None,
    };

    crate::targets::peripheral_header::generate((thread_group.0, &peripheral), thread_group.1)
}
