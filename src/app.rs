use crate::calc;
use crate::model::*;
use crate::prefs::Preferences;
use crate::{pages, view};
use eframe::egui;
use std::collections::HashSet;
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
    ExporterDevis,
    ExporterFabrication,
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
    prefs: Preferences,
    chemin: Option<PathBuf>,
    selection: Selection,
    assistant: Option<Assistant>,
    /// (index du sous-ensemble, index du vantail) des vantaux ouverts
    ouverts: HashSet<(usize, usize)>,
    /// zoom de la vue de dessus (1, 2 ou 3)
    zoom_dessus: f32,
    afficher_cotes: bool,
    afficher_apropos: bool,
    afficher_prefs: bool,
    statut: String,
}

impl Default for App {
    fn default() -> Self {
        Self {
            projet: None,
            prefs: Preferences::charger(),
            chemin: None,
            selection: Selection::Projet,
            assistant: None,
            ouverts: HashSet::new(),
            zoom_dessus: 2.0,
            afficher_cotes: true,
            afficher_apropos: false,
            afficher_prefs: false,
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

    /// Demande un nom de fichier puis écrit le contenu produit par `generer`.
    fn exporter(
        &mut self,
        filtre: &str,
        extension: &str,
        suffixe: &str,
        generer: fn(&Projet, &Preferences) -> Vec<u8>,
    ) {
        let Some(p) = &self.projet else {
            self.statut = "Créez d'abord un projet.".into();
            return;
        };
        let mut dialogue = rfd::FileDialog::new()
            .add_filter(filtre, &[extension])
            .set_file_name(format!("{} - {suffixe}.{extension}", p.nom));
        if let Some(dossier) = self.chemin.as_ref().and_then(|c| c.parent()) {
            dialogue = dialogue.set_directory(dossier);
        }
        if let Some(mut chemin) = dialogue.save_file() {
            if chemin.extension().is_none() {
                chemin.set_extension(extension);
            }
            match std::fs::write(&chemin, generer(p, &self.prefs)) {
                Ok(()) => self.statut = format!("Exporté : {}", chemin.display()),
                Err(e) => self.statut = format!("Erreur d'export : {e}"),
            }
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
                    {
            self.ouverts.clear();
        }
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
                {
            self.ouverts.clear();
        }
                self.statut = "Nouveau projet créé.".into();
            }
            Action::Ouvrir => self.ouvrir(),
            Action::Enregistrer => self.enregistrer(),
            Action::EnregistrerSous => self.enregistrer_sous(),
            Action::ExporterDevis => {
                self.exporter("Classeur OpenDocument", "ods", "devis", crate::export::devis)
            }
            Action::ExporterFabrication => self.exporter(
                "Document PDF",
                "pdf",
                "fabrication",
                crate::export::fiche_fabrication,
            ),
            Action::AjouterSous => match &self.projet {
                Some(p) => {
                    self.assistant = Some(Assistant {
                        page: 0,
                        brouillon: SousEnsemble {
                            nom: format!("Volet {}", p.sous_ensembles.len() + 1),
                            epaisseur_mm: self.prefs.epaisseur_defaut(TypeVolet::Provencal),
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
                    {
            self.ouverts.clear();
        }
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
                    let projet = self.projet.is_some();
                    if ui
                        .add_enabled(projet, egui::Button::new("Exporter le devis (OpenOffice .ods)…"))
                        .clicked()
                    {
                        action = Some(Action::ExporterDevis);
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(projet, egui::Button::new("Exporter la fiche de fabrication (PDF)…"))
                        .clicked()
                    {
                        action = Some(Action::ExporterFabrication);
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
                    ui.separator();
                    if ui.button("Préférences…").clicked() {
                        self.afficher_prefs = true;
                        ui.close_menu();
                    }
                });
                ui.menu_button("Vue", |ui| {
                    ui.checkbox(&mut self.afficher_cotes, "Afficher les cotes");
                    ui.separator();
                    ui.label("Zoom de la vue de dessus");
                    ui.radio_value(&mut self.zoom_dessus, 1.0, "x1 (aligné sur la vue de face)");
                    ui.radio_value(&mut self.zoom_dessus, 2.0, "x2");
                    ui.radio_value(&mut self.zoom_dessus, 3.0, "x3");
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
            .default_width(380.0)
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
                            });
                            ui.separator();
                            let t = p.totaux(&self.prefs);
                            egui::Grid::new("synthese_projet").num_columns(2).show(ui, |ui| {
                                ui.label("Sous-ensembles");
                                ui.label(p.sous_ensembles.len().to_string());
                                ui.end_row();
                                ui.label("Bois à commander");
                                ui.label(format!("{:.3} m³", t.volume_commande_m3));
                                ui.end_row();
                                ui.label("Poids des volets");
                                ui.label(format!("{:.1} kg", t.poids_kg));
                                ui.end_row();
                                ui.label("Prix d'achat");
                                ui.label(format!("{:.2} €", t.achats));
                                ui.end_row();
                                ui.label("Coût main-d'œuvre");
                                ui.label(format!("{:.2} €", t.main_oeuvre));
                                ui.end_row();
                                ui.label("Prix de vente fourniture");
                                ui.label(format!("{:.2} €", t.vente_fourniture));
                                ui.end_row();
                                ui.label("Pose (à part)");
                                ui.label(format!("{:.2} €", t.pose));
                                ui.end_row();
                                ui.label("Bénéfice total");
                                ui.label(format!("{:.2} €", t.benefice));
                                ui.end_row();
                            });
                        }
                        Selection::Sous(i) => {
                            if let Some(se) = p.sous_ensembles.get_mut(i) {
                                let c = calc::calculer(se, &self.prefs);
                                if let Some(err) = &c.erreur {
                                    ui.colored_label(egui::Color32::LIGHT_RED, err);
                                } else {
                                    egui::CollapsingHeader::new("Résumé des coûts")
                                        .default_open(true)
                                        .show(ui, |ui| pages::resume_couts(ui, &c, &self.prefs));
                                }
                                ui.separator();
                                for (n, titre) in pages::PAGES.iter().enumerate() {
                                    egui::CollapsingHeader::new(*titre)
                                        .default_open(true)
                                        .show(ui, |ui| pages::page_ui(ui, n, se, &self.prefs));
                                }
                            }
                        }
                    });
                }
            });

        // --- Vue centrale ---
        egui::CentralPanel::default().show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(ui.available_size(), egui::Sense::click());
            let painter = ui.painter_at(rect);
            let texte = ui.visuals().text_color();
            let fond = ui.visuals().panel_fill;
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
                        let se = &p.sous_ensembles[i];
                        let c = calc::calculer(se, &self.prefs);
                        let ouverts: Vec<bool> = (0..c.vantaux.len())
                            .map(|k| self.ouverts.contains(&(i, k)))
                            .collect();
                        let haut = egui::Rect::from_min_max(
                            rect.min,
                            egui::pos2(rect.max.x, rect.min.y + rect.height() * 0.6),
                        );
                        let bas = egui::Rect::from_min_max(egui::pos2(rect.min.x, haut.max.y), rect.max);
                        let g = view::geometrie(haut, se, &c, &ouverts);
                        let zones = view::face(&painter, haut, &g, se, &c, &ouverts, self.afficher_cotes, texte);
                        view::dessus(&painter, bas, &g, se, &c, &self.prefs, self.zoom_dessus, texte, fond);
                        if resp.clicked() {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                if let Some(k) = zones.iter().position(|r| r.contains(pos)) {
                                    if !self.ouverts.remove(&(i, k)) {
                                        self.ouverts.insert((i, k));
                                    }
                                }
                            }
                        }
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
                                let c = calc::calculer(se, &self.prefs);
                                let g = view::geometrie(zone, se, &c, &[]);
                                view::face(&painter, zone, &g, se, &c, &[], self.afficher_cotes, texte);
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
                    pages::page_ui(ui, a.page, &mut a.brouillon, &self.prefs);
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

        // --- Préférences ---
        if self.afficher_prefs {
            let mut ouvert = true;
            egui::Window::new("Préférences")
                .open(&mut ouvert)
                .default_width(460.0)
                .default_height(560.0)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(ui.available_height() - 40.0)
                        .show(ui, |ui| pages::prefs_ui(ui, &mut self.prefs));
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Enregistrer").clicked() {
                            match self.prefs.sauver() {
                                Ok(c) => self.statut = format!("Préférences enregistrées : {}", c.display()),
                                Err(e) => self.statut = format!("Erreur d'enregistrement des préférences : {e}"),
                            }
                        }
                        if ui.button("Recharger").clicked() {
                            self.prefs = Preferences::charger();
                        }
                        if ui.button("Valeurs par défaut").clicked() {
                            self.prefs = Preferences::default();
                        }
                    });
                });
            self.afficher_prefs = ouvert;
        }

        // --- À propos ---
        egui::Window::new("À propos")
            .open(&mut self.afficher_apropos)
            .show(ctx, |ui| {
                ui.label("Volets 0.4 : chiffrage et débit de volets bois.");
            });

        if let Some(a) = action {
            self.executer(ctx, a);
        }
    }
}
