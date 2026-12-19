//! Rechnungen für den Bit-Schalter: 8 Bits → Zahl, Hex, Zeichen.

/// Macht aus 8 Schaltern eine Zahl von 0 bis 255.
/// `bits[0]` ist das höchstwertige Bit (Stellenwert 128), `bits[7]` das niedrigste (1).
pub fn bits_zu_zahl(bits: [bool; 8]) -> u8 {
    // „Verdoppeln und addieren“: Von links nach rechts wird der bisherige Wert
    // verdoppelt (eine Stelle nach links geschoben) und das neue Bit addiert.
    // Beispiel 0010 1010: 0,0,1,2,5,10,21,42 → 42
    let mut zahl = 0;
    for bit in bits {
        zahl = zahl * 2 + u8::from(bit); // `u8::from(true)` ist 1, `false` ist 0
    }
    zahl
}

/// Die Zahl in Hexadezimal-Schreibweise, z. B. 42 → "0x2A".
pub fn als_hex(zahl: u8) -> String {
    // `{:02X}`: mindestens 2 Stellen, mit führender Null, Großbuchstaben
    format!("0x{zahl:02X}")
}

/// Das ASCII-Zeichen zur Zahl, nur für druckbare Zeichen (32 bis 126).
/// Steuerzeichen wie „Zeilenumbruch“ (10) ergeben `None`.
pub fn als_zeichen(zahl: u8) -> Option<char> {
    (32..=126).contains(&zahl).then(|| char::from(zahl))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_beispiele() {
        assert_eq!(bits_zu_zahl([false; 8]), 0);
        assert_eq!(bits_zu_zahl([true; 8]), 255);
        assert_eq!(bits_zu_zahl([false, false, false, false, false, false, false, true]), 1);
        assert_eq!(bits_zu_zahl([true, false, false, false, false, false, false, false]), 128);
        assert_eq!(bits_zu_zahl([false, false, true, false, true, false, true, false]), 42);
    }

    #[test]
    fn hex_und_zeichen() {
        assert_eq!(als_hex(42), "0x2A");
        assert_eq!(als_hex(7), "0x07");
        assert_eq!(als_zeichen(65), Some('A'));
        assert_eq!(als_zeichen(32), Some(' '));
        assert_eq!(als_zeichen(10), None);
        assert_eq!(als_zeichen(127), None);
        assert_eq!(als_zeichen(200), None);
    }
}
