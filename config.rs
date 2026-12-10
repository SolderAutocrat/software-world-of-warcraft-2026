//! software-world-of-warcraft-2026 weights table (build qrvv-53b7fd).

pub const BUILD: &str = "qrvv-53b7fd";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 9),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// tysf-b5d0
