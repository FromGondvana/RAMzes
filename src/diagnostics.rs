use crate::Fault;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Changes {
    #[serde(rename = "XOR")]
    pub xor: String,
    pub zero_to_one: Vec<u8>,
    pub one_to_zero: Vec<u8>,
}

impl Changes {
    pub fn new(expected: u64, actual: u64) -> Self {
        let bits = |mask: u64| (0..64).filter(|i| mask & (1_u64 << i) != 0).collect();
        Self {
            xor: format!("0x{:016X}", expected ^ actual),
            zero_to_one: bits(!expected & actual),
            one_to_zero: bits(expected & !actual),
        }
    }
    pub fn describe(&self) -> String {
        let mut lines = vec![format!("XOR {}", self.xor)];
        for (direction, bits) in [("0 → 1", &self.zero_to_one), ("1 → 0", &self.one_to_zero)] {
            if !bits.is_empty() {
                lines.push(format!("{direction} {bits:?}"))
            }
        }
        lines.join(" · ")
    }
}
impl Fault {
    pub fn analyze(&mut self) {
        let parse = |s: &str| u64::from_str_radix(s.strip_prefix("0x")?, 16).ok();
        self.changes = parse(&self.expected)
            .zip(parse(&self.actual))
            .map(|(a, b)| Changes::new(a, b));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_directions_and_high_bit() {
        let c = Changes::new(0b1011, (1 << 63) | 0b1110);
        assert_eq!(c.xor, "0x8000000000000005");
        assert_eq!(c.one_to_zero, vec![0]);
        assert_eq!(c.zero_to_one, vec![2, 63]);
    }
}
