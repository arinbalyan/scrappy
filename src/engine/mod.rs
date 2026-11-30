// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Arin Balyan
// Last modified: 2026-11-27

//! Scrape engine and runtime contract.
//!
//! See documentation/006-architecture.md.

// Rust guideline compliant 2026-10-09

pub mod attention;
pub mod breaker;
pub mod challenge;
pub mod classification;
pub mod contract;
pub mod dedup;
pub mod governor;
pub mod limits;
pub mod memory;
pub mod pagination;
pub mod pipeline;
pub mod retry;
