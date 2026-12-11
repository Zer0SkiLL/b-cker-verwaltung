use verwaltung_core::ahv::{is_valid, normalize};

/// Hängt die EAN-13-Prüfziffer an die ersten zwölf Ziffern an (unabhängig von der Implementierung).
fn with_check_digit(first12: &str) -> String {
    let sum: u32 = first12
        .chars()
        .enumerate()
        .map(|(i, c)| c.to_digit(10).unwrap() * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    format!("{first12}{}", (10 - sum % 10) % 10)
}

#[test]
fn normalize_formats_thirteen_digits() {
    assert_eq!(normalize("7561234567897"), "756.1234.5678.97");
    assert_eq!(normalize(" 756.1234.5678.97 "), "756.1234.5678.97");
}

#[test]
fn normalize_keeps_other_input_trimmed() {
    assert_eq!(normalize("12345"), "12345");
    assert_eq!(normalize("  12345 "), "12345");
    assert_eq!(normalize(""), "");
}

#[test]
fn valid_number_with_correct_check_digit() {
    let number = with_check_digit("756123456789");
    assert_eq!(number, "7561234567897");
    assert!(is_valid(&number));
    assert!(is_valid("756.1234.5678.97"));
}

#[test]
fn invalid_check_digit_prefix_or_length() {
    assert!(!is_valid("7561234567890"));
    let wrong_prefix = with_check_digit("123123456789");
    assert!(!is_valid(&wrong_prefix));
    assert!(!is_valid("756123456789"));
    assert!(!is_valid(""));
}
