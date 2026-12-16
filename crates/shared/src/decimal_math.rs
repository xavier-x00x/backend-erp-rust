//! Operasi desimal bersama untuk perhitungan kuantitas.

use bigdecimal::{BigDecimal, RoundingMode, Zero};

/// Akar kuadrat desimal dengan metode Newton, dibulatkan ke 9 angka desimal.
///
/// Nilai nol atau negatif menghasilkan nol.
pub fn sqrt(value: &BigDecimal) -> BigDecimal {
    if value <= &BigDecimal::zero() {
        return BigDecimal::zero();
    }

    let two = BigDecimal::from(2);
    let mut guess = if value > &BigDecimal::from(1) {
        value.clone()
    } else {
        BigDecimal::from(1)
    };

    for _ in 0..80 {
        let next = ((&guess + value / &guess) / &two).with_scale_round(12, RoundingMode::HalfUp);
        if next == guess {
            break;
        }
        guess = next;
    }

    guess.with_scale_round(9, RoundingMode::HalfUp)
}
