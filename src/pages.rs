//! Pages de saisie d'un sous-ensemble (assistant + panneau de propriétés)
//! et tableau des préférences.

use crate::calc;
use crate::model::*;
use crate::prefs::Preferences;
use eframe::egui::{self, Color32, Ui};
use std::ops::RangeInclusive;

pub const PAGES: [&str; 6] = [
    "Type et essence",
    "Dimensions du tableau",
    "Vantaux",
    "Quincaillerie",
    "Finition",
    "Résumé et estimation",
];

/// Ligne de grille : libellé à gauche, liste déroulante à droite.
fn ligne_combo<T: Copy + PartialEq>(
    ui: &mut Ui,
    titre: &str,
    courant: &mut T,
    tous: &[T],
    label: fn(&T) -> &'static str,
) {
    ui.label(titre);
    egui::ComboBox::new(titre, "")
        .selected_text(label(courant))
        .show_ui(ui, |ui| {
            for v in tous {
                ui.selectable_value(courant, *v, label(v));
            }
        });
    ui.end_row();
}

fn ligne_mm(ui: &mut Ui, titre: &str, v: &mut f32, unite: &str, plage: RangeInclusive<f32>) {
    ui.label(titre);
    ui.add(egui::DragValue::new(v).range(plage).suffix(format!(" {unite}")));
    ui.end_row();
}

/// Valeur surchargeable : case à cocher + valeur (grisée = valeur des préférences).
fn ligne_surcharge(ui: &mut Ui, titre: &str, val: &mut Option<f32>, defaut: f32, unite: &str, plage: RangeInclusive<f32>) {
    ui.label(titre);
    ui.horizontal(|ui| {
        let mut actif = val.is_some();
        if ui
            .checkbox(&mut actif, "")
            .on_hover_text("Cocher pour remplacer la valeur des préférences")
            .changed()
        {
            *val = if actif { Some(defaut) } else { None };
        }
        match val {
            Some(v) => {
                ui.add(egui::DragValue::new(v).range(plage).suffix(format!(" {unite}")));
            }
            None => {
                let mut d = defaut;
                ui.add_enabled(false, egui::DragValue::new(&mut d).suffix(format!(" {unite}")));
            }
        }
    });
    ui.end_row();
}

fn euros(v: f32) -> String {
    format!("{:.2} €", v)
}

pub fn page_ui(ui: &mut Ui, page: usize, se: &mut SousEnsemble, p: &Preferences) {
    match page {
        0 => {
            egui::Grid::new("g0").num_columns(2).show(ui, |ui| {
                ui.label("Nom");
                ui.text_edit_singleline(&mut se.nom);
                ui.end_row();
                let avant = se.type_volet;
                ligne_combo(ui, "Type de volet", &mut se.type_volet, TypeVolet::ALL, TypeVolet::label);
                if avant != se.type_volet && (se.epaisseur_mm - p.epaisseur_defaut(avant)).abs() < 0.01 {
                    se.epaisseur_mm = p.epaisseur_defaut(se.type_volet);
                }
                ligne_combo(ui, "Essence", &mut se.essence, Essence::ALL, Essence::label);
                ui.label("Emboîtures");
                ui.add_enabled(
                    se.type_volet != TypeVolet::Provencal,
                    egui::Checkbox::new(&mut se.emboiture, "avec emboîtures"),
                );
                ui.end_row();
                ligne_combo(ui, "Période de fabrication", &mut se.mois_fabrication, Mois::ALL, Mois::label);
                ligne_surcharge(ui, "Humidité du bois mesurée", &mut se.humidite_pct, p.humidite_defaut_pct, "%", 5.0..=30.0);
            });
        }
        1 => {
            egui::Grid::new("g1").num_columns(2).show(ui, |ui| {
                ligne_mm(ui, "Hauteur du tableau", &mut se.hauteur_mm, "mm", 100.0..=4000.0);
                ligne_mm(ui, "Largeur du tableau", &mut se.largeur_mm, "mm", 100.0..=4000.0);
                ligne_mm(ui, "Épaisseur totale du volet", &mut se.epaisseur_mm, "mm", 10.0..=100.0);
                ui.label("Cintre");
                ui.checkbox(&mut se.avec_cintre, "avec cintre");
                ui.end_row();
                ui.label("Hauteur du cintre");
                ui.add_enabled(
                    se.avec_cintre,
                    egui::DragValue::new(&mut se.hauteur_cintre_mm).range(10.0..=2000.0).suffix(" mm"),
                );
                ui.end_row();
                ligne_combo(ui, "Type de battement", &mut se.battement, Battement::ALL, Battement::label);
                ligne_surcharge(ui, "Jeu extérieur tableau", &mut se.jeu_exterieur_mm, p.jeu_exterieur_mm, "mm", 0.0..=30.0);
                ligne_surcharge(ui, "Jeu battement", &mut se.jeu_battement_mm, p.jeu_battement_mm, "mm", 0.0..=30.0);
                ligne_surcharge(
                    ui,
                    "Largeur de lame visible",
                    &mut se.largeur_lame_visible_mm,
                    p.largeur_lame_visible_mm,
                    "mm",
                    30.0..=200.0,
                );
            });
        }
        2 => {
            for v in Vantaux::ALL {
                ui.radio_value(&mut se.vantaux, *v, v.label());
            }
        }
        3 => {
            egui::Grid::new("g3").num_columns(2).show(ui, |ui| {
                ui.label("Pentures");
                ui.checkbox(&mut se.pentures, "avec pentures");
                ui.end_row();
                ligne_combo(ui, "Pose", &mut se.pose_gond, PoseGond::ALL, PoseGond::label);
                ui.label("Espagnolette");
                ui.checkbox(&mut se.espagnolette, "oui");
                ui.end_row();
                ui.label("Arrêt");
                ui.checkbox(&mut se.arret, "oui");
                ui.end_row();
            });
        }
        4 => {
            egui::Grid::new("g4").num_columns(2).show(ui, |ui| {
                ligne_combo(ui, "Finition", &mut se.finition, Finition::ALL, Finition::label);
            });
        }
        _ => resume(ui, se, p),
    }
}

/// Bloc de synthèse des coûts (affiché en haut du sous-ensemble).
pub fn resume_couts(ui: &mut Ui, c: &calc::Calcul, p: &Preferences) {
    if c.erreur.is_some() {
        return;
    }
    egui::Grid::new("couts").num_columns(2).striped(true).show(ui, |ui| {
        let ligne = |ui: &mut Ui, a: &str, b: String| {
            ui.label(a);
            ui.label(b);
            ui.end_row();
        };
        ligne(ui, "Coût main-d'œuvre", format!("{} ({:.1} h)", euros(c.cout_main_oeuvre), c.heures));
        ligne(ui, "Prix d'achat", euros(c.achats()));
        ligne(
            ui,
            &format!("Prix de vente fourniture (marge {:.0} %)", p.marge_fournitures_pct),
            euros(c.vente_fourniture(p)),
        );
        ligne(ui, "Prix de vente volet (MO + fourniture)", euros(c.vente_volet(p)));
        ligne(ui, "Pose (à part)", format!("{} ({:.1} h)", euros(c.cout_pose), c.heures_pose));
        ligne(ui, "Bénéfice total", euros(c.benefice(p)));
    });
}

fn resume(ui: &mut Ui, se: &SousEnsemble, p: &Preferences) {
    let c = calc::calculer(se, p);
    if let Some(err) = &c.erreur {
        ui.colored_label(Color32::LIGHT_RED, err);
        return;
    }
    for a in &c.avertissements {
        ui.colored_label(Color32::YELLOW, a);
    }
    resume_couts(ui, &c, p);
    ui.separator();
    egui::Grid::new("g5").num_columns(2).striped(true).show(ui, |ui| {
        let ligne = |ui: &mut Ui, a: &str, b: String| {
            ui.label(a);
            ui.label(b);
            ui.end_row();
        };
        ligne(ui, "Volet", format!("{} / {}", se.type_volet.label(), se.essence.label()));
        ligne(ui, "Tableau", format!("{:.0} x {:.0} x {:.0} mm", se.largeur_mm, se.hauteur_mm, se.epaisseur_mm));
        ligne(ui, "Vantaux", format!("{} de {:.1} mm", c.vantaux.len(), c.vantaux[0].largeur_mm));
        ligne(ui, "Lames (total)", format!("{} (largeur visible {:.0} mm)", c.nb_lames, c.largeur_lame));
        ligne(ui, "Gonds", format!("{} ({} par vantail)", c.nb_gonds, c.nb_gonds_par_vantail));
        if c.provencal {
            ligne(
                ui,
                "Pointes inox A2 (clous)",
                format!(
                    "{} pointes de {:.0} mm, {} boîte(s), {}",
                    c.nb_clous,
                    c.longueur_clou_mm,
                    c.nb_boites_clous,
                    euros(c.cout_clous)
                ),
            );
        }
        ligne(ui, "Pentures", c.nb_pentures.to_string());
        ligne(ui, "Arrêts", c.nb_arrets.to_string());
        ligne(ui, "Espagnolettes", c.nb_espagnolettes.to_string());
        ligne(ui, "Battements", c.nb_battements.to_string());
        ligne(
            ui,
            "Surface à peindre, 1 couche",
            format!(
                "{:.2} m² (2 faces + chants {:.2} + languettes {:.2})",
                c.surface_une_couche_m2, c.surface_peinture_m2, c.surface_prepeint_m2
            ),
        );
        ligne(
            ui,
            "Surface totale à peindre (cumul des couches)",
            format!("{:.2} m²", c.surface_totale_peinture_m2),
        );
        ligne(
            ui,
            "Produit de finition nécessaire (avec rab)",
            format!("{:.2} L", c.litres_finition),
        );
        if c.litres_xyloprim > 0.0 {
            ligne(ui, "Xyloprim nécessaire (avec rab)", format!("{:.2} L", c.litres_xyloprim));
        }
        ligne(ui, "Humidité du bois à la fabrication", format!("{:.1} %", c.humidite_moyenne));
        ligne(
            ui,
            "Humidité maximale en service",
            format!("{:.1} % ({})", c.humidite_max, c.mois_humide),
        );
        ligne(
            ui,
            "Dilatation d'une lame",
            format!("{:.2} mm pour {:.0} mm de large", c.dilatation_mm, c.largeur_lame),
        );
        ligne(
            ui,
            "Humidité minimale en service",
            format!("{:.1} % ({})", c.humidite_min, c.mois_sec),
        );
        ligne(ui, "Retrait d'une lame (période sèche)", format!("{:.2} mm", c.retrait_mm));
        ligne(ui, "Jeu entre lames en été (jeu + retrait)", format!("{:.2} mm", c.jeu_ete_mm));
        ligne(ui, "Jeu entre lames", format!("{:.2} mm", c.jeu_entre_lames));
        ligne(ui, "Bois brut (pièces)", format!("{:.4} m³", c.volume_brut_m3));
        ligne(ui, "Bois à commander", format!("{:.4} m³", c.volume_commande_m3));
        ligne(ui, "Bois", euros(c.cout_bois));
        ligne(ui, "Quincaillerie", euros(c.cout_quincaillerie));
        ligne(ui, "Finition (fournitures)", euros(c.cout_finition));
    });
    ui.add_space(4.0);
    ui.strong("Surface, volume fini, poids");
    egui::Grid::new("g5b").striped(true).show(ui, |ui| {
        ui.label("");
        ui.strong("Sous-ensemble");
        for k in 0..c.par_vantail.len() {
            ui.strong(format!("Vantail {}", k + 1));
        }
        ui.end_row();
        ui.label("Surface");
        ui.label(format!("{:.2} m²", c.surface_m2));
        for s in &c.par_vantail {
            ui.label(format!("{:.2} m²", s.surface_m2));
        }
        ui.end_row();
        ui.label("À peindre, 1 couche (faces + chants)");
        ui.label(format!("{:.3} m²", c.surface_peinture_m2));
        for s in &c.par_vantail {
            ui.label(format!("{:.3} m²", s.surface_peinture_m2));
        }
        ui.end_row();
        ui.label("Languettes (1 couche)");
        ui.label(format!("{:.3} m²", c.surface_prepeint_m2));
        for s in &c.par_vantail {
            ui.label(format!("{:.3} m²", s.surface_prepeint_m2));
        }
        ui.end_row();
        ui.label("Volume");
        ui.label(format!("{:.4} m³", c.volume_fini_m3));
        for s in &c.par_vantail {
            ui.label(format!("{:.4} m³", s.volume_fini_m3));
        }
        ui.end_row();
        ui.label("Poids");
        ui.label(format!("{:.1} kg", c.poids_kg));
        for s in &c.par_vantail {
            ui.label(format!("{:.1} kg", s.poids_kg));
        }
        ui.end_row();
    });
    if !c.finition_detail.is_empty() {
        egui::CollapsingHeader::new("Détail de la finition (pots)").default_open(true).show(ui, |ui| {
            for l in &c.finition_detail {
                ui.label(l);
            }
        });
    }
    egui::CollapsingHeader::new("Détail des temps (hors pose)").show(ui, |ui| {
        for (nom, h) in &c.temps {
            ui.label(format!("{nom} : {:.2} h", h));
        }
    });
    egui::CollapsingHeader::new("Liste de débit").default_open(true).show(ui, |ui| {
        egui::ScrollArea::horizontal().show(ui, |ui| {
            egui::Grid::new("debit").striped(true).spacing([10.0, 3.0]).show(ui, |ui| {
                for t in [
                    "Vantail", "Lame", "Nb", "Long. fini", "Larg. fini", "Ép. fini", "Long. brut", "Larg. brut", "Ép. brut",
                ] {
                    ui.strong(t);
                }
                ui.end_row();
                for x in &c.pieces {
                    ui.label(&x.libelle);
                    ui.label(&x.genre);
                    ui.label(x.nb.to_string());
                    ui.label(format!("{:.0}", x.longueur_fini));
                    ui.label(format!("{:.0}", x.largeur_fini));
                    ui.label(format!("{:.1}", x.epaisseur_fini));
                    ui.label(format!("{:.0}", x.longueur_brut));
                    ui.label(format!("{:.0}", x.largeur_brut));
                    ui.label(format!("{:.0}", x.epaisseur_brut));
                    ui.end_row();
                }
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Préférences
// ---------------------------------------------------------------------------

fn champ(ui: &mut Ui, label: &str, v: &mut f32, unite: &str) {
    ui.label(label);
    ui.add(
        egui::DragValue::new(v)
            .range(0.0..=1_000_000.0)
            .speed(0.05)
            .max_decimals(3)
            .suffix(format!(" {unite}")),
    );
    ui.end_row();
}

fn groupe(ui: &mut Ui, titre: &str, ouvert: bool, contenu: impl FnOnce(&mut Ui)) {
    egui::CollapsingHeader::new(titre).default_open(ouvert).show(ui, |ui| {
        egui::Grid::new(titre).num_columns(2).striped(true).show(ui, contenu);
    });
}

pub fn prefs_ui(ui: &mut Ui, p: &mut Preferences) {
    groupe(ui, "Taux horaire et temps", true, |ui| {
        champ(ui, "Taux horaire HT", &mut p.taux_horaire, "€/h");
        champ(ui, "Débit", &mut p.temps_debit_h_m3, "h/m³");
        champ(ui, "Dégauchissage", &mut p.temps_degau_h_m3, "h/m³");
        champ(ui, "Rabotage", &mut p.temps_rabot_h_m3, "h/m³");
        champ(ui, "Réglage passe toupie", &mut p.temps_reglage_toupie_h, "h");
        champ(ui, "Passage d'une lame à la toupie", &mut p.temps_passe_lame_min, "min");
        champ(ui, "Ponçage", &mut p.temps_poncage_min_m2, "min/m²");
        champ(ui, "Clouage", &mut p.temps_clouage_min_m2, "min/m²");
        champ(ui, "Assemblage", &mut p.assemblage_min_lame, "min/lame");
        champ(ui, "Languette d'about des lames (emboîture)", &mut p.temps_languette_emboiture_min, "min/vantail");
        champ(ui, "Pose", &mut p.pose_h_vantail, "h/vantail");
    });
    groupe(ui, "Pointes inox A2 (provençaux)", true, |ui| {
        champ(ui, "Prix des pointes", &mut p.prix_pointes_kg, "€/kg");
        champ(ui, "Poids d'une boîte", &mut p.poids_boite_pointes_kg, "kg");
        for (i, t) in p.pointes.iter_mut().enumerate() {
            champ(ui, &format!("Pointe {} : longueur", i + 1), &mut t.longueur_mm, "mm");
            champ(ui, &format!("Pointe {} : pièces au kilo", i + 1), &mut t.pieces_par_kg, "pièces/kg");
        }
    });
    groupe(ui, "Marge", true, |ui| {
        champ(ui, "Marge sur fournitures (% du prix de vente)", &mut p.marge_fournitures_pct, "%");
    });
    groupe(ui, "Finition", true, |ui| {
        ui.label("Couches de lasure / peinture sur les faces (hors Xyloprim)");
        ui.add(egui::DragValue::new(&mut p.couches_finition).range(0..=10));
        ui.end_row();
        champ(ui, "Rendement", &mut p.rendement_m2_litre, "m²/L");
        champ(ui, "Rab de peinture (marge sur le besoin)", &mut p.marge_peinture_pct, "%");
        champ(ui, "Prix lasure", &mut p.prix_lasure_litre, "€/L");
        champ(ui, "Prix peinture microporeuse", &mut p.prix_peinture_litre, "€/L");
        champ(ui, "Prix Xyloprim (1 couche, châtaignier/exotique)", &mut p.prix_xyloprim_litre, "€/L");
        champ(ui, "Préparation (par couche)", &mut p.peinture_preparation_min, "min");
        champ(ui, "Nettoyage (par couche)", &mut p.peinture_nettoyage_min, "min");
        champ(ui, "Application (par couche)", &mut p.peinture_min_m2, "min/m²");
    });
    groupe(ui, "Jeux et sections", true, |ui| {
        champ(ui, "Jeu extérieur tableau", &mut p.jeu_exterieur_mm, "mm");
        champ(ui, "Jeu battement", &mut p.jeu_battement_mm, "mm");
        champ(ui, "Largeur de lame visible", &mut p.largeur_lame_visible_mm, "mm");
        champ(ui, "Taille languette", &mut p.languette_mm, "mm");
        champ(ui, "Taille languette double", &mut p.languette_double_mm, "mm");
        champ(ui, "Épaisseur languette", &mut p.epaisseur_languette_mm, "mm");
        champ(ui, "Jeu inter-lame", &mut p.jeu_inter_lame_mm, "mm");
        champ(ui, "Hauteur visible de l'emboîture", &mut p.largeur_emboiture_mm, "mm");
        champ(ui, "Recouvrement mi-bois", &mut p.recouvrement_mi_bois_mm, "mm");
        champ(ui, "Largeur couvre-joint (rapporté)", &mut p.largeur_couvre_joint_mm, "mm");
        champ(ui, "Chanfrein des lames (clef)", &mut p.chanfrein_mm, "mm");
        champ(ui, "Épaisseur par défaut, provençaux", &mut p.epaisseur_defaut_provencal_mm, "mm");
        champ(ui, "Épaisseur par défaut, volets à clef", &mut p.epaisseur_defaut_clef_mm, "mm");
    });
    groupe(ui, "Bois brut", true, |ui| {
        champ(ui, "Perte sur bois brut", &mut p.perte_brut_pct, "%");
        champ(ui, "Surcote largeur brut", &mut p.surcote_largeur_brut_mm, "mm");
        champ(ui, "Surcote longueur brut", &mut p.surcote_longueur_brut_mm, "mm");
        champ(ui, "Largeur finie en plus, 2 lames extérieures", &mut p.surcote_lames_ext_mm, "mm");
        champ(ui, "Grande longueur à partir de", &mut p.grande_longueur_mm, "mm");
    });
    groupe(ui, "Humidité", false, |ui| {
        champ(ui, "Humidité du bois par défaut", &mut p.humidite_defaut_pct, "%");
        champ(ui, "Humidité à saturation des fibres (HSF)", &mut p.hsf_pct, "%");
        champ(ui, "Épisode pluvieux : humidité de l'air", &mut p.humidite_air_pointe_pct, "%");
        champ(ui, "Épisode pluvieux : température", &mut p.temperature_pointe_c, "°C");
        champ(ui, "Épisode sec : humidité de l'air", &mut p.humidite_air_secheresse_pct, "%");
        champ(ui, "Épisode sec : température", &mut p.temperature_secheresse_c, "°C");
        champ(ui, "Jeu maximal souhaité en été", &mut p.jeu_ete_max_mm, "mm");
        for (i, m) in Mois::ALL.iter().enumerate() {
            champ(ui, &format!("{} : température moyenne", m.label()), &mut p.temperature_mois[i], "°C");
            champ(ui, &format!("{} : humidité relative de l'air", m.label()), &mut p.humidite_air_mois[i], "%");
            ui.label("      bois à l'équilibre");
            ui.label(format!(
                "{:.1} %",
                crate::climat::humidite_equilibre(p.temperature_mois[i], p.humidite_air_mois[i])
            ));
            ui.end_row();
        }
    });
    groupe(ui, "Quincaillerie (prix HT)", true, |ui| {
        champ(ui, "Gond parpaing", &mut p.prix_gond, "€");
        champ(ui, "Penture", &mut p.prix_penture, "€");
        champ(ui, "Espagnolette (par paire de vantaux)", &mut p.prix_espagnolette, "€");
        champ(ui, "Arrêt (par vantail)", &mut p.prix_arret, "€");
        champ(ui, "Battement (par jonction)", &mut p.prix_battement, "€");
        champ(ui, "Hauteur de changement du nombre de gonds", &mut p.seuil_hauteur_gonds_mm, "mm");
        ui.label("Gonds par vantail sous ce seuil");
        ui.add(egui::DragValue::new(&mut p.gonds_sous_seuil).range(1..=6));
        ui.end_row();
        ui.label("Gonds par vantail au-dessus");
        ui.add(egui::DragValue::new(&mut p.gonds_au_dessus).range(1..=6));
        ui.end_row();
    });
    egui::CollapsingHeader::new("Bois (prix, densité, dilatation)")
        .default_open(true)
        .show(ui, |ui| {
            egui::Grid::new("bois").num_columns(5).striped(true).show(ui, |ui| {
                ui.strong("Essence");
                ui.strong("Prix €/m³");
                ui.strong("Densité kg/m³");
                ui.strong("Retrait tg %");
                ui.strong("Retrait rd %");
                ui.end_row();
                for b in p.bois.iter_mut() {
                    ui.label(b.essence.label());
                    ui.add(egui::DragValue::new(&mut b.prix_m3).range(0.0..=20000.0).suffix(" €"));
                    ui.add(egui::DragValue::new(&mut b.densite_kg_m3).range(100.0..=1500.0));
                    ui.add(egui::DragValue::new(&mut b.retrait_tg_pct).range(0.0..=20.0).speed(0.1));
                    ui.add(egui::DragValue::new(&mut b.retrait_rd_pct).range(0.0..=20.0).speed(0.1));
                    ui.end_row();
                }
            });
        });
}
