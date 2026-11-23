//! Pages de saisie d'un sous-ensemble, partagées entre l'assistant (popup)
//! et le panneau de propriétés.

use crate::model::*;
use eframe::egui::{self, Ui};

pub const PAGES: [&str; 6] = [
    "Type et essence",
    "Dimensions du tableau",
    "Vantaux",
    "Quincaillerie",
    "Finition",
    "Résumé et estimation",
];

fn combo<T: Copy + PartialEq>(
    ui: &mut Ui,
    titre: &str,
    courant: &mut T,
    tous: &[T],
    label: fn(&T) -> &'static str,
) {
    egui::ComboBox::from_label(titre)
        .selected_text(label(courant))
        .show_ui(ui, |ui| {
            for v in tous {
                ui.selectable_value(courant, *v, label(v));
            }
        });
}

fn euros(v: f32) -> String {
    format!("{:.2} €", v)
}

pub fn page_ui(ui: &mut Ui, page: usize, se: &mut SousEnsemble, taux: f32) {
    match page {
        0 => {
            ui.horizontal(|ui| {
                ui.label("Nom :");
                ui.text_edit_singleline(&mut se.nom);
            });
            combo(ui, "Type de volet", &mut se.type_volet, TypeVolet::ALL, TypeVolet::label);
            combo(ui, "Essence", &mut se.essence, Essence::ALL, Essence::label);
        }
        1 => {
            egui::Grid::new("g1").num_columns(2).show(ui, |ui| {
                ui.label("Hauteur du tableau");
                ui.add(egui::DragValue::new(&mut se.hauteur_mm).range(100.0..=4000.0).suffix(" mm"));
                ui.end_row();
                ui.label("Largeur du tableau");
                ui.add(egui::DragValue::new(&mut se.largeur_mm).range(100.0..=4000.0).suffix(" mm"));
                ui.end_row();
                ui.label("Cintre");
                ui.checkbox(&mut se.avec_cintre, "oui");
                ui.end_row();
                ui.label("Hauteur du cintre");
                ui.add_enabled(
                    se.avec_cintre,
                    egui::DragValue::new(&mut se.hauteur_cintre_mm).range(10.0..=2000.0).suffix(" mm"),
                );
                ui.end_row();
            });
            combo(ui, "Battement", &mut se.battement, Battement::ALL, Battement::label);
        }
        2 => {
            for v in Vantaux::ALL {
                ui.radio_value(&mut se.vantaux, *v, v.label());
            }
        }
        3 => {
            ui.checkbox(&mut se.pentures, "Avec pentures");
            combo(ui, "Pose", &mut se.pose_gond, PoseGond::ALL, PoseGond::label);
            ui.checkbox(&mut se.espagnolette, "Espagnolette");
            ui.checkbox(&mut se.arret, "Arrêt");
        }
        4 => {
            combo(ui, "Finition", &mut se.finition, Finition::ALL, Finition::label);
        }
        _ => {
            let e = se.estimer(taux);
            egui::Grid::new("g5").num_columns(2).striped(true).show(ui, |ui| {
                let mut ligne = |ui: &mut Ui, a: &str, b: String| {
                    ui.label(a);
                    ui.label(b);
                    ui.end_row();
                };
                ligne(ui, "Volet", format!("{} / {}", se.type_volet.label(), se.essence.label()));
                ligne(ui, "Tableau", format!("{:.0} x {:.0} mm", se.largeur_mm, se.hauteur_mm));
                ligne(ui, "Vantaux", se.vantaux.label().to_string());
                ligne(ui, "Surface", format!("{:.2} m²", e.surface_m2));
                ligne(ui, "Volume de bois (avec chutes)", format!("{:.3} m³", e.volume_bois_m3));
                ligne(ui, "Bois", euros(e.cout_bois));
                ligne(ui, "Quincaillerie", euros(e.cout_quincaillerie));
                ligne(ui, "Finition (fournitures)", euros(e.cout_finition));
                ligne(ui, "Achats", euros(e.achats()));
                ligne(ui, "Main d'œuvre", format!("{:.1} h = {}", e.heures, euros(e.cout_main_oeuvre)));
                ligne(ui, "Total HT", euros(e.total_ht()));
            });
        }
    }
}
