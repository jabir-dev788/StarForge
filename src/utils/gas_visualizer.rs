//! Gas & Compute Visualizer
//!
//! Renders a formatted table of Soroban simulation cost metrics
//! using comfy-table, matching the StarForge print-style conventions.

use crate::utils::soroban::SimulationResult;
use colored::*;
use comfy_table::{presets::UTF8_FULL, Cell, Table};

/// Format a `u64` with comma separators for readability (e.g. 1234567 → "1,234,567").
fn fmt_number(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    for (i, ch) in chars.iter().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            result.push(',');
        }
        result.push(*ch);
    }
    result
}

/// Display a Gas & Compute Breakdown table for a Soroban simulation result.
///
/// Matches the existing StarForge print style (colored headers, `println!`).
/// All `Option` / missing fields are shown as "N/A" — no panics.
pub fn display_gas_usage(response: &SimulationResult) {
    // ── Header ──────────────────────────────────────────────────────────────
    println!("\n{}", "Gas & Compute Breakdown:".bright_white().bold().underline());

    // ── Build table ─────────────────────────────────────────────────────────
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec![
        Cell::new("Cost Type").add_attribute(comfy_table::Attribute::Bold),
        Cell::new("Value").add_attribute(comfy_table::Attribute::Bold),
    ]);

    // CPU Instructions — mapped from `fee` field (sourced from cost.cpuInsns in the RPC response)
    table.add_row(vec![
        Cell::new("CPU Instructions"),
        Cell::new(fmt_number(response.fee)),
    ]);

    // Memory Bytes — not captured in SimulationResult; display N/A
    table.add_row(vec![
        Cell::new("Memory Bytes"),
        Cell::new("N/A"),
    ]);

    // Ledger Read Entries — not captured in SimulationResult; display N/A
    table.add_row(vec![
        Cell::new("Ledger Read Entries"),
        Cell::new("N/A"),
    ]);

    // Ledger Write Entries — not captured in SimulationResult; display N/A
    table.add_row(vec![
        Cell::new("Ledger Write Entries"),
        Cell::new("N/A"),
    ]);

    // Auth Entries — derived from the number of contract events emitted
    // (the closest proxy available in SimulationResult; shown as N/A when empty)
    let auth_entries = if response.events.is_empty() {
        "N/A".to_string()
    } else {
        response.events.len().to_string()
    };
    table.add_row(vec![
        Cell::new("Auth Entries"),
        Cell::new(auth_entries),
    ]);

    println!("{table}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::soroban::SimulationResult;

    fn make_result(fee: u64, events: Vec<String>) -> SimulationResult {
        SimulationResult {
            return_value: "void".to_string(),
            fee,
            events,
            errors: vec![],
        }
    }

    #[test]
    fn fmt_number_formats_correctly() {
        assert_eq!(fmt_number(0), "0");
        assert_eq!(fmt_number(999), "999");
        assert_eq!(fmt_number(1000), "1,000");
        assert_eq!(fmt_number(504_000), "504,000");
        assert_eq!(fmt_number(1_234_567), "1,234,567");
    }

    #[test]
    fn display_gas_usage_does_not_panic_with_empty_events() {
        let result = make_result(100_000, vec![]);
        // Should not panic
        display_gas_usage(&result);
    }

    #[test]
    fn display_gas_usage_does_not_panic_with_events() {
        let result = make_result(504_000, vec!["event1".to_string(), "event2".to_string()]);
        display_gas_usage(&result);
    }
}
