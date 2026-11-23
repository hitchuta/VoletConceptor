use crate::model::*;
use crate::{pages, view};
use eframe::egui;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
enum Selection {
    Projet,
    Sous(usize),
}

enum Action {
    Nouveau,
    Ouvrir,
    Enregistrer,
    EnregistrerSous,
    AjouterSous,
    SupprimerSous,
    Quitter,
}

struct Assistant {
    page: usize,
    brouillon: SousEnsemble,
}

pub struct App {
    projet: Option<Projet>,
    chemin: Option<PathBuf>,
    selection: Selection,
    assistant: Option<Assistant>,
    afficher_cotes: bool,
    afficher_apropos: bool,
    statut: String,
}

impl Default for App {
    fn default() -> Self {
        Self {
            projet: None,
            chemin: None,
            selection: Selection::Projet,
            assistant: None,
            afficher_cotes: true,
            afficher_apropos: false,
            statut: "Fichier > Nouveau projet pour commencer.".into(),
        }
    }
}

impl App {
    fn enregistrer_sous(&mut self) {
        let Some(p) = &self.projet else { return };
        let choix = rfd::FileDialog::new()
            .add_filter("Projet volets", &["volets"])
            .set_file_name(format!("{}.volets", p.nom))
            .save_file();
        if let Some(chemin) = choix {
            match p.sauver(&chemin) {
                Ok(()) => {
                    self.statut = format!("Enregistré : {}", chemin.display());
                    self.chemin = Some(chemin);
                }
                Err(e) => self.statut = format!("Erreur d'enregistrement : {e}"),
            }
        }
    }

    fn enregistrer(&mut self) {
        match (&self.projet, self.chemin.clone()) {
            (Some(p), Some(chemin)) => match p.sauver(&chemin) {
                Ok(()) => self.statut = format!("Enregistré : {}", chemin.display()),
                Err(e) => self.statut = format!("Erreur d'enregistrement : {e}"),
            },
            (Some(_), None) => self.enregistrer_sous(),
            _ => {}
        }
    }

    fn ouvrir(&mut self) {
        let choix = rfd::FileDialog::new()
            .add_filter("Projet volets", &["volets"])
            .pick_file();
        if let Some(chemin) = choix {
            match Projet::charger(&chemin) {
                Ok(p) => {
                    self.projet = Some(p);
                    self.statut = format!("Ouvert : {}", chemin.display());
                    self.chemin = Some(chemin);
                    self.selection = Selection::Projet;
                }
                Err(e) => self.statut = format!("Erreur d'ouverture : {e}"),
            }
        }
    }

    fn executer(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::Nouveau => {
                self.projet = Some(Projet::default());
                self.chemin = None;
                self.selection = Selection::Projet;
                self.statut = "Nouveau projet créé.".into();
            }
            Action::Ouvrir => self.ouvrir(),
            Action::Enregistrer => self.enregistrer(),
            Action::EnregistrerSous => self.enregistrer_sous(),
            Action::AjouterSous => match &self.projet {
                Some(p) => {
                    self.assistant = Some(Assistant {
                        page: 0,
                        brouillon: SousEnsemble {
                            nom: format!("Volet {}", p.sous_ensembles.len() + 1),
                            ..Default::default()
                        },
                    });
                }
                None => self.statut = "Créez d'abord un projet.".into(),
            },
            Action::SupprimerSous => {
                if let (Selection::Sous(i), Some(p)) = (self.selection, &mut self.projet) {
                    if i < p.sous_ensembles.len() {
                        p.sous_ensembles.remove(i);
                    }
                    self.selection = Selection::Projet;
                }
            }
            Action::Quitter => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut action: Option<Action> = None;

        // --- Barre de menu ---
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("Fichier", |ui| {
                    if ui.button("Nouveau projet").clicked() {
                        action = Some(Action::Nouveau);
                        ui.close_menu();
                    }
                    if ui.button("Ouvrir…").clicked() {
                        action = Some(Action::Ouvrir);
                        ui.close_menu();
                    }
                    if ui.button("Enregistrer").clicked() {
                        action = Some(Action::Enregistrer);
                        ui.close_menu();
                    }
                    if ui.button("Enregistrer sous…").clicked() {
                        action = Some(Action::EnregistrerSous);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Quitter").clicked() {
                        action = Some(Action::Quitter);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Édition", |ui| {
                    if ui.button("Ajouter un sous-ensemble").clicked() {
                        action = Some(Action::AjouterSous);
                        ui.close_menu();
                    }
                    if ui.button("Supprimer le sous-ensemble sélectionné").clicked() {
                        action = Some(Action::SupprimerSous);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Vue", |ui| {
                    ui.checkbox(&mut self.afficher_cotes, "Afficher les cotes");
                });
                ui.menu_button("À propos", |ui| {
                    if ui.button("À propos de Volets").clicked() {
                        self.afficher_apropos = true;
                        ui.close_menu();
                    }
                });
            });
        });

        // --- Barre de statut ---
        egui::TopBottomPanel::bottom("statut").show(ctx, |ui| {
            ui.label(&self.statut);
        });

        // --- Arborescence (gauche) ---
        egui::SidePanel::left("arbre")
            .default_width(230.0)
            .show(ctx, |ui| {
                ui.heading("Projet");
                ui.separator();
                match &self.projet {
                    None => {
                        ui.label("Aucun projet ouvert.");
                    }
                    Some(p) => {
                        if ui
                            .selectable_label(self.selection == Selection::Projet, format!("[P] {}", p.nom))
                            .clicked()
                        {
                            self.selection = Selection::Projet;
                        }
                        ui.indent("sous_ensembles", |ui| {
                            for (i, se) in p.sous_ensembles.iter().enumerate() {
                                if ui
                                    .selectable_label(self.selection == Selection::Sous(i), &se.nom)
                                    .clicked()
                                {
                                    self.selection = Selection::Sous(i);
                                }
                            }
                        });
                        ui.add_space(8.0);
                        if ui.button("+ Ajouter un sous-ensemble").clicked() {
                            action = Some(Action::AjouterSous);
                        }
                    }
                }
            });

        // --- Propriétés (droite) ---
        egui::SidePanel::right("proprietes")
            .default_width(340.0)
            .show(ctx, |ui| {
                ui.heading("Propriétés");
                ui.separator();
                if let Some(p) = &mut self.projet {
                    egui::ScrollArea::vertical().show(ui, |ui| match self.selection {
                        Selection::Projet => {
                            egui::Grid::new("props_projet").num_columns(2).show(ui, |ui| {
                                ui.label("Nom");
                                ui.text_edit_singleline(&mut p.nom);
                                ui.end_row();
                                ui.label("Client");
                                ui.text_edit_singleline(&mut p.client);
                                ui.end_row();
                                ui.label("Adresse");
                                ui.text_edit_singleline(&mut p.adresse);
                                ui.end_row();
                                ui.label("Taux horaire HT");
                                ui.add(egui::DragValue::new(&mut p.taux_horaire).range(0.0..=500.0).suffix(" €/h"));
                                ui.end_row();
                            });
                            ui.separator();
                            egui::Grid::new("synthese_projet").num_columns(2).show(ui, |ui| {
                                ui.label("Sous-ensembles");
                                ui.label(p.sous_ensembles.len().to_string());
                                ui.end_row();
                                ui.label("Coût des achats");
                                ui.label(format!("{:.2} €", p.cout_achats()));
                                ui.end_row();
                                ui.label("Coût total HT");
                                ui.label(format!("{:.2} €", p.cout_total_ht()));
                                ui.end_row();
                            });
                        }
                        Selection::Sous(i) => {
                            let taux = p.taux_horaire;
                            if let Some(se) = p.sous_ensembles.get_mut(i) {
                                for (n, titre) in pages::PAGES.iter().enumerate() {
                                    egui::CollapsingHeader::new(*titre)
                                        .default_open(true)
                                        .show(ui, |ui| pages::page_ui(ui, n, se, taux));
                                }
                            }
                        }
                    });
                }
            });

        // --- Vue centrale ---
        egui::CentralPanel::default().show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            let texte = ui.visuals().text_color();
            match &self.projet {
                None => {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "Fichier > Nouveau projet",
                        egui::FontId::proportional(18.0),
                        texte,
                    );
                }
                Some(p) => match self.selection {
                    Selection::Sous(i) if i < p.sous_ensembles.len() => {
                        view::dessiner(&painter, rect, &p.sous_ensembles[i], self.afficher_cotes, texte);
                    }
                    _ => {
                        if p.sous_ensembles.is_empty() {
                            painter.text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "Aucun sous-ensemble : Édition > Ajouter",
                                egui::FontId::proportional(18.0),
                                texte,
                            );
                        } else {
                            let n = p.sous_ensembles.len() as f32;
                            let largeur = rect.width() / n;
                            for (i, se) in p.sous_ensembles.iter().enumerate() {
                                let zone = egui::Rect::from_min_size(
                                    egui::pos2(rect.min.x + largeur * i as f32, rect.min.y),
                                    egui::vec2(largeur, rect.height()),
                                );
                                view::dessiner(&painter, zone, se, self.afficher_cotes, texte);
                                painter.text(
                                    zone.center_top() + egui::vec2(0.0, 10.0),
                                    egui::Align2::CENTER_TOP,
                                    &se.nom,
                                    egui::FontId::proportional(14.0),
                                    texte,
                                );
                            }
                        }
                    }
                },
            }
        });

        // --- Assistant de création (popup en 6 pages) ---
        let mut fin: Option<bool> = None;
        if let Some(a) = &mut self.assistant {
            let taux = self.projet.as_ref().map(|p| p.taux_horaire).unwrap_or(55.0);
            egui::Window::new("Nouveau sous-ensemble")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.strong(format!(
                        "Page {}/{} : {}",
                        a.page + 1,
                        pages::PAGES.len(),
                        pages::PAGES[a.page]
                    ));
                    ui.separator();
                    pages::page_ui(ui, a.page, &mut a.brouillon, taux);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.add_enabled(a.page > 0, egui::Button::new("< Précédent")).clicked() {
                            a.page -= 1;
                        }
                        if a.page + 1 < pages::PAGES.len() {
                            if ui.button("Suivant >").clicked() {
                                a.page += 1;
                            }
                        } else if ui.button("Valider").clicked() {
                            fin = Some(true);
                        }
                        if ui.button("Annuler").clicked() {
                            fin = Some(false);
                        }
                    });
                });
        }
        if let Some(valide) = fin {
            if let Some(a) = self.assistant.take() {
                if valide {
                    if let Some(p) = &mut self.projet {
                        p.sous_ensembles.push(a.brouillon);
                        self.selection = Selection::Sous(p.sous_ensembles.len() - 1);
                    }
                }
            }
        }

        // --- À propos ---
        egui::Window::new("À propos")
            .open(&mut self.afficher_apropos)
            .show(ctx, |ui| {
                ui.label("Volets 0.1 : chiffrage et débit de volets bois.");
            });

        if let Some(a) = action {
            self.executer(ctx, a);
        }
    }
}
