//! AHV-Nummer (Schweizer Sozialversicherungsnummer): Normalisierung und Prüfung.
//!
//! Die Nummer ist sensibel und gehört nur in die Datenbank und den Gesamtexport.

/// Nur Ziffern behalten; bei genau 13 Ziffern als `756.1234.5678.97`, sonst die getrimmte Eingabe.
pub fn normalize(raw: &str) -> String {
    let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    if digits.len() == 13 {
        format!(
            "{}.{}.{}.{}",
            &digits[0..3],
            &digits[3..7],
            &digits[7..11],
            &digits[11..13]
        )
    } else {
        raw.trim().to_string()
    }
}

/// 13 Ziffern, beginnt mit 756, EAN-13-Prüfziffer stimmt.
pub fn is_valid(raw: &str) -> bool {
    let digits: Vec<u32> = raw.chars().filter_map(|c| c.to_digit(10)).collect();
    if digits.len() != 13 || digits[..3] != [7, 5, 6] {
        return false;
    }
    let sum: u32 = digits[..12]
        .iter()
        .enumerate()
        .map(|(i, d)| d * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    (10 - sum % 10) % 10 == digits[12]
}
