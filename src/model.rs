//! Modèle de données : un Projet contient des SousEnsemble (un emplacement de volet).
//! Les prix et temps de fabrication ci-dessous sont des VALEURS PROVISOIRES à calibrer.

use crate::calc;
use crate::prefs::Preferences;
use serde::{Deserialize, Serialize};
use std::path::Path;

macro_rules! choix {
    ($name:ident { $($var:ident => $label:expr),+ $(,)? }) => {
        #[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($var),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$var),+];
            pub fn label(&self) -> &'static str {
                match self { $($name::$var => $label),+ }
            }
        }
    };
}

choix!(TypeVolet {
    Provencal => "Provençaux",
    SimpleCle => "Simple à clé",
    Persienne => "Persienne",
});
choix!(Essence {
    Exotique => "Bois exotique (Sipo)",
    PinDuNord => "Pin du nord",
    Chataignier => "Châtaignier",
});
choix!(Battement {
    Rapporte => "Rapporté",
    MiBois => "Mi-bois",
});
choix!(Vantaux {
    Un => "1 vantail",
    DeuxBattement => "2 vantaux avec battement",
    DeuxPliants => "2 vantaux pliants",
    TroisRepliables => "3 vantaux repliables avec battement",
    QuatreRepliables => "4 vantaux repliables avec battement",
});
choix!(PoseGond {
    Neuf => "Gonds neufs",
    Existant => "Gonds existants",
});
choix!(Finition {
    Aucune => "Sans finition",
    Lasure => "Lasure",
    PeintureMicroporeuse => "Peinture microporeuse",
});

choix!(Mois {
    Janvier => "Janvier",
    Fevrier => "Février",
    Mars => "Mars",
    Avril => "Avril",
    Mai => "Mai",
    Juin => "Juin",
    Juillet => "Juillet",
    Aout => "Août",
    Septembre => "Septembre",
    Octobre => "Octobre",
    Novembre => "Novembre",
    Decembre => "Décembre",
});

impl Mois {
    /// Position dans l'année, 0 = janvier.
    pub fn index(&self) -> usize {
        Self::ALL.iter().position(|m| m == self).unwrap_or(0)
    }
}

impl Vantaux {
    /// Vrai si les vantaux se ferment l'un sur l'autre avec un battement.
    pub fn battement(&self) -> bool {
        !matches!(self, Vantaux::Un | Vantaux::DeuxPliants)
    }

    pub fn nb(&self) -> usize {
        match self {
            Vantaux::Un => 1,
            Vantaux::DeuxBattement | Vantaux::DeuxPliants => 2,
            Vantaux::TroisRepliables => 3,
            Vantaux::QuatreRepliables => 4,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct SousEnsemble {
    pub nom: String,
    pub type_volet: TypeVolet,
    pub essence: Essence,
    /// Hauteur totale du tableau, au point le plus haut (cintre inclus).
    pub hauteur_mm: f32,
    pub largeur_mm: f32,
    /// Épaisseur totale (finie) du volet.
    pub epaisseur_mm: f32,
    pub avec_cintre: bool,
    /// Flèche du cintre (hauteur de l'arc).
    pub hauteur_cintre_mm: f32,
    pub battement: Battement,
    pub vantaux: Vantaux,
    pub pentures: bool,
    pub pose_gond: PoseGond,
    pub espagnolette: bool,
    pub arret: bool,
    pub finition: Finition,
    pub emboiture: bool,
    /// Mois de fabrication : donne l'humidité du bois à la fabrication (climat de la région).
    pub mois_fabrication: Mois,
    // Surcharges des préférences (None = valeur des préférences)
    pub jeu_exterieur_mm: Option<f32>,
    pub jeu_battement_mm: Option<f32>,
    pub largeur_lame_visible_mm: Option<f32>,
    pub humidite_pct: Option<f32>,
}

impl Default for SousEnsemble {
    fn default() -> Self {
        Self {
            nom: "Volet".into(),
            type_volet: TypeVolet::Provencal,
            essence: Essence::PinDuNord,
            hauteur_mm: 1400.0,
            largeur_mm: 1000.0,
            epaisseur_mm: 40.0,
            avec_cintre: false,
            hauteur_cintre_mm: 150.0,
            battement: Battement::Rapporte,
            vantaux: Vantaux::DeuxBattement,
            pentures: true,
            pose_gond: PoseGond::Neuf,
            espagnolette: true,
            arret: true,
            finition: Finition::Lasure,
            emboiture: false,
            mois_fabrication: Mois::Septembre,
            jeu_exterieur_mm: None,
            jeu_battement_mm: None,
            largeur_lame_visible_mm: None,
            humidite_pct: None,
        }
    }
}

impl SousEnsemble {
    pub fn cintre_effectif(&self) -> f32 {
        if self.avec_cintre {
            self.hauteur_cintre_mm.clamp(0.0, self.hauteur_mm)
        } else {
            0.0
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Projet {
    pub nom: String,
    pub client: String,
    pub adresse: String,
    pub sous_ensembles: Vec<SousEnsemble>,
}

impl Default for Projet {
    fn default() -> Self {
        Self {
            nom: "Nouveau projet".into(),
            client: String::new(),
            adresse: String::new(),
            sous_ensembles: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Totaux {
    pub achats: f32,
    pub vente_fourniture: f32,
    pub main_oeuvre: f32,
    pub pose: f32,
    pub benefice: f32,
    pub volume_commande_m3: f32,
    pub poids_kg: f32,
}

impl Projet {
    pub fn totaux(&self, prefs: &Preferences) -> Totaux {
        let mut t = Totaux::default();
        for se in &self.sous_ensembles {
            let c = calc::calculer(se, prefs);
            t.achats += c.achats();
            t.vente_fourniture += c.vente_fourniture(prefs);
            t.main_oeuvre += c.cout_main_oeuvre;
            t.pose += c.cout_pose;
            t.benefice += c.benefice(prefs);
            t.volume_commande_m3 += c.volume_commande_m3;
            t.poids_kg += c.poids_kg;
        }
        t
    }

    pub fn sauver(&self, chemin: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(chemin, json).map_err(|e| e.to_string())
    }

    pub fn charger(chemin: &Path) -> Result<Self, String> {
        let txt = std::fs::read_to_string(chemin).map_err(|e| e.to_string())?;
        serde_json::from_str(&txt).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aller_retour_json() {
        let mut p = Projet::default();
        p.sous_ensembles.push(SousEnsemble::default());
        let json = serde_json::to_string(&p).unwrap();
        let q: Projet = serde_json::from_str(&json).unwrap();
        assert_eq!(q.sous_ensembles.len(), 1);
    }

    #[test]
    fn calcul_positif() {
        let c = calc::calculer(&SousEnsemble::default(), &Preferences::default());
        assert!(c.erreur.is_none());
        assert!(c.achats() > 0.0);
    }
}
