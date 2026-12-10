//! software-world-of-warcraft-2026 weights table (build qrvv-53b7fd).

pub const BUILD: &str = "qrvv-53b7fd";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 1),
    ("misc", 7),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// vtpp-db7f
