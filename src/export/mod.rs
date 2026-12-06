//! Exports du projet :
//! - devis au format OpenDocument (classeur .ods, ouvert par LibreOffice / OpenOffice Calc) ;
//! - fiche de fabrication en PDF (liste de débit et plans).
//!
//! Les deux formats sont écrits directement (archive ZIP non compressée, PDF texte),
//! sans dépendance supplémentaire.

mod fabrication;
mod ods;
mod pdf;
mod zip;

pub use fabrication::fiche_fabrication;
pub use ods::devis;

/// Date du jour (UTC) : (année, mois, jour).
pub fn aujourd_hui() -> (i32, u32, u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    civil((secs / 86_400) as i64)
}

/// Jours depuis le 1er janvier 1970 -> (année, mois, jour), calendrier grégorien.
fn civil(jours: i64) -> (i32, u32, u32) {
    let z = jours + 719_468;
    let ere = z.div_euclid(146_097);
    let doe = z - ere * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + ere * 400 + if m <= 2 { 1 } else { 0 };
    (y as i32, m as u32, d as u32)
}

pub fn date_texte((a, m, j): (i32, u32, u32)) -> String {
    format!("{j:02}/{m:02}/{a}")
}

/// Nombre à la française : virgule décimale.
pub fn nombre(v: f32, decimales: usize) -> String {
    format!("{v:.decimales$}").replace('.', ",")
}

pub fn euros(v: f32) -> String {
    format!("{} €", nombre(v, 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(19_723), (2024, 1, 1));
        assert_eq!(civil(19_782), (2024, 2, 29));
        assert_eq!(date_texte((2026, 12, 6)), "06/12/2026");
    }
}
