//! Modèle de données : un Projet contient des SousEnsemble (un emplacement de volet).
//! Les prix et temps de fabrication ci-dessous sont des VALEURS PROVISOIRES à calibrer.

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
    Exotique => "Bois exotique",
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

impl Vantaux {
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
}

impl Default for SousEnsemble {
    fn default() -> Self {
        Self {
            nom: "Volet".into(),
            type_volet: TypeVolet::Provencal,
            essence: Essence::PinDuNord,
            hauteur_mm: 1400.0,
            largeur_mm: 1000.0,
            avec_cintre: false,
            hauteur_cintre_mm: 150.0,
            battement: Battement::Rapporte,
            vantaux: Vantaux::DeuxBattement,
            pentures: true,
            pose_gond: PoseGond::Neuf,
            espagnolette: true,
            arret: true,
            finition: Finition::Lasure,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Estimation {
    pub surface_m2: f32,
    pub volume_bois_m3: f32,
    pub cout_bois: f32,
    pub cout_quincaillerie: f32,
    pub cout_finition: f32,
    pub heures: f32,
    pub cout_main_oeuvre: f32,
}

impl Estimation {
    pub fn achats(&self) -> f32 {
        self.cout_bois + self.cout_quincaillerie + self.cout_finition
    }
    pub fn total_ht(&self) -> f32 {
        self.achats() + self.cout_main_oeuvre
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

    pub fn estimer(&self, taux_horaire: f32) -> Estimation {
        let w = self.largeur_mm / 1000.0;
        let h = self.hauteur_mm / 1000.0;
        let c = self.cintre_effectif() / 1000.0;
        // rectangle + segment parabolique (2/3 du rectangle circonscrit)
        let surface = w * (h - c) + w * c * 2.0 / 3.0;
        let n = self.vantaux.nb() as f32;

        // Bois : épaisseur 27 mm, 35 % de chutes (provisoire)
        let volume = surface * 0.027 * 1.35;
        let prix_m3 = match self.essence {
            Essence::Exotique => 3200.0,
            Essence::PinDuNord => 1100.0,
            Essence::Chataignier => 2200.0,
        };
        let cout_bois = volume * prix_m3;

        let mut quinc = 0.0;
        if self.pentures {
            quinc += 45.0 * n;
        }
        if self.pose_gond == PoseGond::Neuf {
            quinc += 30.0 * n;
        }
        if self.espagnolette {
            quinc += 55.0 * (n / 2.0).ceil();
        }
        if self.arret {
            quinc += 18.0 * n;
        }

        let (matiere_m2_face, h_fin_m2) = match self.finition {
            Finition::Aucune => (0.0, 0.0),
            Finition::Lasure => (6.0, 1.0),
            Finition::PeintureMicroporeuse => (9.0, 1.8),
        };
        let cout_finition = surface * 2.0 * matiere_m2_face;

        let h_m2 = match self.type_volet {
            TypeVolet::Provencal => 7.0,
            TypeVolet::SimpleCle => 5.0,
            TypeVolet::Persienne => 9.0,
        };
        let coef_cintre = if self.avec_cintre { 1.25 } else { 1.0 };
        let heures = surface * (h_m2 * coef_cintre + h_fin_m2) + 0.5 * n;

        Estimation {
            surface_m2: surface,
            volume_bois_m3: volume,
            cout_bois,
            cout_quincaillerie: quinc,
            cout_finition,
            heures,
            cout_main_oeuvre: heures * taux_horaire,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Projet {
    pub nom: String,
    pub client: String,
    pub adresse: String,
    pub taux_horaire: f32,
    pub sous_ensembles: Vec<SousEnsemble>,
}

impl Default for Projet {
    fn default() -> Self {
        Self {
            nom: "Nouveau projet".into(),
            client: String::new(),
            adresse: String::new(),
            taux_horaire: 55.0,
            sous_ensembles: Vec::new(),
        }
    }
}

impl Projet {
    pub fn cout_achats(&self) -> f32 {
        self.sous_ensembles
            .iter()
            .map(|s| s.estimer(self.taux_horaire).achats())
            .sum()
    }

    pub fn cout_total_ht(&self) -> f32 {
        self.sous_ensembles
            .iter()
            .map(|s| s.estimer(self.taux_horaire).total_ht())
            .sum()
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
    fn estimation_positive() {
        let e = SousEnsemble::default().estimer(55.0);
        assert!(e.total_ht() > 0.0);
    }
}
