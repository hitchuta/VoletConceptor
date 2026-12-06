//! Humidité d'équilibre du bois en fonction de la température et de l'humidité
//! relative de l'air. Table d'équilibre hygroscopique tirée du fichier de calcul de
//! retrait de Daniel Drecq (BLB bois) : pour chaque température, humidité relative de
//! l'air (%) qui correspond à un taux d'humidité du bois de 2 % à 30 %.

/// Taux d'humidité du bois (%) des 24 colonnes de la table.
const U: [f32; 24] = [
    2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 22.0,
    24.0, 26.0, 28.0, 30.0,
];

const TEMPS: [f32; 5] = [0.0, 10.0, 20.0, 30.0, 40.0];

/// Humidité relative de l'air (%) pour chaque colonne de `U`, à 0, 10, 20, 30 et 40 °C.
const RH: [[f32; 24]; 5] = [
    [
        6.33, 11.33, 16.11, 22.5, 26.94, 33.33, 39.17, 45.83, 51.11, 56.18, 61.67, 66.72, 70.0, 73.89, 76.78, 79.44,
        82.11, 84.44, 86.56, 88.89, 91.17, 93.22, 95.0, 97.11,
    ],
    [
        6.78, 11.67, 16.67, 22.28, 27.72, 34.22, 39.89, 46.0, 52.28, 57.84, 62.78, 67.78, 71.39, 74.72, 77.67, 80.56,
        83.11, 84.89, 86.94, 89.72, 91.67, 93.61, 95.56, 97.78,
    ],
    [
        7.5, 12.22, 17.22, 22.89, 28.88, 35.56, 41.33, 47.67, 54.17, 59.44, 64.33, 68.89, 73.06, 75.83, 78.44, 81.39,
        84.17, 85.83, 87.78, 90.56, 92.44, 94.44, 96.11, 98.89,
    ],
    [
        8.06, 13.06, 18.61, 24.44, 31.11, 37.78, 43.89, 49.94, 56.39, 61.61, 66.11, 70.83, 75.0, 77.5, 79.89, 82.89,
        85.5, 86.94, 88.89, 91.56, 93.33, 95.44, 97.22, 99.9,
    ],
    [
        8.89, 14.44, 20.0, 26.61, 33.39, 40.28, 46.72, 52.89, 58.89, 64.17, 68.44, 72.78, 76.94, 79.17, 81.39, 84.33,
        86.67, 88.44, 89.75, 92.5, 94.39, 96.56, 98.78, 100.0,
    ],
];

/// Taux d'humidité du bois (%) à l'équilibre avec l'air à `rh` % pour une ligne de la table.
fn humidite_pour(rh_ligne: &[f32; 24], rh: f32) -> f32 {
    if rh <= rh_ligne[0] {
        return U[0] * rh / rh_ligne[0];
    }
    for j in 1..24 {
        if rh <= rh_ligne[j] {
            let f = (rh - rh_ligne[j - 1]) / (rh_ligne[j] - rh_ligne[j - 1]);
            return U[j - 1] + f * (U[j] - U[j - 1]);
        }
    }
    U[23]
}

/// Humidité d'équilibre du bois (%) pour une température (°C, 0 à 40) et une
/// humidité relative de l'air (%, 0 à 100), par interpolation de la table.
pub fn humidite_equilibre(temperature: f32, humidite_air: f32) -> f32 {
    let t = temperature.clamp(0.0, 40.0);
    let rh = humidite_air.clamp(0.0, 100.0);
    let i = ((t / 10.0).floor() as usize).min(3);
    let f = (t - TEMPS[i]) / 10.0;
    let a = humidite_pour(&RH[i], rh);
    let b = humidite_pour(&RH[i + 1], rh);
    a + f * (b - a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valeur_du_tableur() {
        // 20 °C et 70 % d'humidité de l'air -> environ 13,2 % (valeur du fichier Drecq)
        assert!((humidite_equilibre(20.0, 70.0) - 13.2).abs() < 0.2);
        // 40 °C et 50 % -> environ 8,5 %
        assert!((humidite_equilibre(40.0, 50.0) - 8.5).abs() < 0.3);
    }

    #[test]
    fn croissante_avec_l_humidite_de_l_air() {
        assert!(humidite_equilibre(15.0, 80.0) > humidite_equilibre(15.0, 60.0));
    }
}
