//! Préférences utilisateur (temps, jeux, prix du bois…), stockées en JSON
//! dans ~/.config/volets/preferences.json (ou $XDG_CONFIG_HOME/volets/).
//! Les valeurs marquées « provisoire » sont des hypothèses à calibrer.

use crate::model::Essence;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Bois {
    pub essence: Essence,
    pub prix_m3: f32,
    /// kg/m³ (provisoire)
    pub densite_kg_m3: f32,
    /// variation de largeur en % par % d'humidité (provisoire)
    pub coef_dilatation: f32,
}

impl Bois {
    pub fn defaut(e: Essence) -> Self {
        match e {
            Essence::PinDuNord => Bois { essence: e, prix_m3: 800.0, densite_kg_m3: 500.0, coef_dilatation: 0.20 },
            Essence::Exotique => Bois { essence: e, prix_m3: 1610.0, densite_kg_m3: 640.0, coef_dilatation: 0.18 },
            Essence::Chataignier => Bois { essence: e, prix_m3: 0.0, densite_kg_m3: 600.0, coef_dilatation: 0.17 },
        }
    }
}

impl Default for Bois {
    fn default() -> Self {
        Bois::defaut(Essence::PinDuNord)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Preferences {
    // --- Taux et temps ---
    pub taux_horaire: f32,
    pub temps_debit_h_m3: f32,
    pub temps_degau_h_m3: f32,
    pub temps_rabot_h_m3: f32,
    pub temps_reglage_toupie_h: f32,
    pub temps_passe_lame_min: f32,
    pub temps_poncage_min_m2: f32,
    pub temps_clouage_min_m2: f32,
    pub peinture_preparation_min: f32,
    pub peinture_nettoyage_min: f32,
    pub peinture_min_m2: f32,
    pub temps_languette_emboiture_min: f32,
    pub assemblage_min_lame: f32,
    pub pose_h_vantail: f32,
    pub marge_fournitures_pct: f32,
    // --- Jeux et sections ---
    pub jeu_exterieur_mm: f32,
    pub jeu_battement_mm: f32,
    pub largeur_lame_visible_mm: f32,
    pub languette_mm: f32,
    pub languette_double_mm: f32,
    pub jeu_inter_lame_mm: f32,
    pub epaisseur_languette_mm: f32,
    pub largeur_emboiture_mm: f32,
    pub recouvrement_mi_bois_mm: f32,
    pub largeur_couvre_joint_mm: f32,
    pub chanfrein_mm: f32,
    // --- Bois brut ---
    pub surcote_largeur_brut_mm: f32,
    pub surcote_longueur_brut_mm: f32,
    pub perte_brut_pct: f32,
    pub grande_longueur_mm: f32,
    // --- Humidité ---
    pub humidite_defaut_pct: f32,
    pub humidite_service_max_pct: f32,
    /// Hiver, printemps, été, automne
    pub humidite_atelier: [f32; 4],
    // --- Quincaillerie (HT) ---
    pub prix_penture: f32,
    pub prix_gond: f32,
    pub prix_espagnolette: f32,
    pub prix_arret: f32,
    pub prix_battement: f32,
    pub seuil_hauteur_gonds_mm: f32,
    pub gonds_sous_seuil: u32,
    pub gonds_au_dessus: u32,
    // --- Finition ---
    pub couches_finition: u32,
    pub rendement_m2_litre: f32,
    pub prix_lasure_litre: f32,
    pub prix_peinture_litre: f32,
    pub prix_xyloprim_litre: f32,
    // --- Base de données bois ---
    pub bois: Vec<Bois>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            taux_horaire: 55.0,
            temps_debit_h_m3: 8.16,
            temps_degau_h_m3: 4.3,
            temps_rabot_h_m3: 2.18,
            temps_reglage_toupie_h: 0.25,
            temps_passe_lame_min: 0.5,
            temps_poncage_min_m2: 10.0,
            temps_clouage_min_m2: 25.0,
            peinture_preparation_min: 10.0,
            peinture_nettoyage_min: 10.0,
            peinture_min_m2: 10.0,
            temps_languette_emboiture_min: 25.0,
            assemblage_min_lame: 1.0,
            pose_h_vantail: 1.0,
            marge_fournitures_pct: 30.0,
            jeu_exterieur_mm: 4.0,
            jeu_battement_mm: 4.0,
            largeur_lame_visible_mm: 80.0,
            languette_mm: 8.0,
            languette_double_mm: 16.0,
            jeu_inter_lame_mm: 1.0,
            epaisseur_languette_mm: 6.0,
            largeur_emboiture_mm: 80.0,
            recouvrement_mi_bois_mm: 20.0,
            largeur_couvre_joint_mm: 40.0,
            chanfrein_mm: 8.0,
            surcote_largeur_brut_mm: 5.0,
            surcote_longueur_brut_mm: 50.0,
            perte_brut_pct: 40.0,
            grande_longueur_mm: 2000.0,
            humidite_defaut_pct: 14.0,
            humidite_service_max_pct: 20.0,
            humidite_atelier: [16.0, 15.0, 12.0, 14.0],
            prix_penture: 20.0,
            prix_gond: 8.88,
            prix_espagnolette: 40.0,
            prix_arret: 5.0,
            prix_battement: 5.0,
            seuil_hauteur_gonds_mm: 1500.0,
            gonds_sous_seuil: 2,
            gonds_au_dessus: 3,
            couches_finition: 3,
            rendement_m2_litre: 12.0,
            prix_lasure_litre: 30.0,
            prix_peinture_litre: 30.0,
            prix_xyloprim_litre: 30.0,
            bois: Essence::ALL.iter().map(|e| Bois::defaut(*e)).collect(),
        }
    }
}

impl Preferences {
    pub fn bois_info(&self, e: Essence) -> Bois {
        self.bois
            .iter()
            .find(|b| b.essence == e)
            .cloned()
            .unwrap_or_else(|| Bois::defaut(e))
    }

    pub fn chemin() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(base.join("volets").join("preferences.json"))
    }

    pub fn charger() -> Self {
        Self::chemin()
            .and_then(|c| std::fs::read_to_string(c).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn sauver(&self) -> Result<PathBuf, String> {
        let chemin = Self::chemin().ok_or("dossier de configuration introuvable")?;
        if let Some(dir) = chemin.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&chemin, json).map_err(|e| e.to_string())?;
        Ok(chemin)
    }
}
