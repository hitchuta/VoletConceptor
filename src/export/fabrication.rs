//! Fiche de fabrication (PDF) :
//! - page de récapitulatif : sous-ensembles, bois à commander, quincaillerie ;
//! - par sous-ensemble : caractéristiques, liste de débit, quincaillerie, finition ;
//! - par sous-ensemble : plan à l'échelle (face extérieure, et face intérieure pour
//!   les provençaux) avec la largeur de chaque lame et les cotes principales.

use super::pdf::{self, Align, Page, A4_PAYSAGE, A4_PORTRAIT, PT_PAR_MM};
use super::{aujourd_hui, date_texte, nombre};
use crate::calc::{self, Calcul};
use crate::model::*;
use crate::prefs::Preferences;

const MARGE: f32 = 40.0;
/// Hauteur réservée à l'en-tête de page.
const ENTETE: f32 = 58.0;
const LARGEUR_UTILE: f32 = A4_PORTRAIT.0 - 2.0 * MARGE;

/// Cote en mm : sans décimale si elle tombe juste, sinon au dixième.
fn mm(v: f32) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        nombre(v, 1)
    }
}

struct Col {
    titre: &'static str,
    largeur: f32,
    align: Align,
}

const fn col(titre: &'static str, largeur: f32, align: Align) -> Col {
    Col { titre, largeur, align }
}

struct Doc {
    pages: Vec<Page>,
    y: f32,
}

impl Doc {
    fn page(&mut self) -> &mut Page {
        self.pages.last_mut().expect("au moins une page")
    }

    fn nouvelle_page(&mut self, format: (f32, f32)) {
        self.pages.push(Page::new(format));
        self.y = format.1 - ENTETE;
    }

    /// Passe à une nouvelle page (portrait) si `h` points ne tiennent plus.
    fn place(&mut self, h: f32) -> bool {
        if self.y - h < MARGE + 10.0 {
            self.nouvelle_page(A4_PORTRAIT);
            true
        } else {
            false
        }
    }

    fn titre(&mut self, s: &str) {
        self.place(34.0);
        self.y -= 16.0;
        let y = self.y;
        self.page().texte(MARGE, y, 15.0, true, Align::Gauche, s);
        self.y -= 10.0;
    }

    fn sous_titre(&mut self, s: &str) {
        self.place(40.0);
        self.y -= 16.0;
        let y = self.y;
        let p = self.page();
        p.texte(MARGE, y, 11.0, true, Align::Gauche, s);
        p.style(0.6, 0.0, 0.0, false);
        p.ligne(MARGE, y - 3.0, MARGE + LARGEUR_UTILE, y - 3.0);
        self.y -= 9.0;
    }

    /// Paragraphe avec retour à la ligne automatique.
    fn paragraphe(&mut self, s: &str, taille: f32, gras: bool) {
        let mut ligne = String::new();
        let mut lignes = Vec::new();
        for mot in s.split_whitespace() {
            let essai = if ligne.is_empty() { mot.to_string() } else { format!("{ligne} {mot}") };
            if pdf::largeur_texte(&essai, taille, gras) > LARGEUR_UTILE && !ligne.is_empty() {
                lignes.push(std::mem::replace(&mut ligne, mot.to_string()));
            } else {
                ligne = essai;
            }
        }
        if !ligne.is_empty() {
            lignes.push(ligne);
        }
        for l in lignes {
            self.place(taille * 1.4);
            self.y -= taille * 1.4;
            let y = self.y;
            self.page().texte(MARGE, y, taille, gras, Align::Gauche, &l);
        }
    }

    /// Liste « libellé : valeur » sur deux colonnes.
    fn cles(&mut self, paires: &[(&str, String)]) {
        for (k, v) in paires {
            self.place(12.5);
            self.y -= 12.5;
            let y = self.y;
            let p = self.page();
            p.texte(MARGE, y, 9.0, true, Align::Gauche, k);
            p.texte(MARGE + 170.0, y, 9.0, false, Align::Gauche, v);
        }
        self.y -= 4.0;
    }

    /// Tableau avec en-tête grisé, répété en cas de changement de page.
    fn tableau(&mut self, cols: &[Col], lignes: &[Vec<String>]) {
        const H_ENTETE: f32 = 16.0;
        const H_LIGNE: f32 = 13.0;
        let entete = |d: &mut Doc| {
            d.y -= H_ENTETE;
            let y = d.y;
            let p = d.page();
            p.style(0.5, 0.0, 0.85, false);
            p.rect(MARGE, y, cols.iter().map(|c| c.largeur).sum(), H_ENTETE, true, true);
            let mut x = MARGE;
            for c in cols {
                p.texte(x + c.largeur / 2.0, y + 5.0, 8.0, true, Align::Centre, c.titre);
                x += c.largeur;
            }
        };
        self.place(H_ENTETE + H_LIGNE);
        entete(self);
        for (i, l) in lignes.iter().enumerate() {
            if self.place(H_LIGNE) {
                entete(self);
            }
            self.y -= H_LIGNE;
            let y = self.y;
            let p = self.page();
            let largeur: f32 = cols.iter().map(|c| c.largeur).sum();
            if i % 2 == 1 {
                p.style(0.3, 0.0, 0.95, false);
                p.rect(MARGE, y, largeur, H_LIGNE, true, false);
            }
            p.style(0.3, 0.7, 0.0, false);
            p.ligne(MARGE, y, MARGE + largeur, y);
            let mut x = MARGE;
            for (c, v) in cols.iter().zip(l) {
                let xt = match c.align {
                    Align::Gauche => x + 3.0,
                    Align::Centre => x + c.largeur / 2.0,
                    Align::Droite => x + c.largeur - 3.0,
                };
                p.texte(xt, y + 4.0, 8.5, false, c.align, v);
                x += c.largeur;
            }
        }
        self.y -= 6.0;
    }
}

/// Construit le PDF de fabrication du projet.
pub fn fiche_fabrication(projet: &Projet, prefs: &Preferences) -> Vec<u8> {
    let date = date_texte(aujourd_hui());
    let calculs: Vec<Calcul> = projet.sous_ensembles.iter().map(|se| calc::calculer(se, prefs)).collect();
    let mut d = Doc { pages: Vec::new(), y: 0.0 };
    d.nouvelle_page(A4_PORTRAIT);
    recapitulatif(&mut d, projet, prefs, &calculs, &date);
    for (se, c) in projet.sous_ensembles.iter().zip(&calculs) {
        d.nouvelle_page(A4_PORTRAIT);
        fiche_sous_ensemble(&mut d, se, c, prefs);
        if c.erreur.is_none() {
            plan(&mut d, se, c, prefs);
        }
    }

    // en-têtes et pieds de page
    let n = d.pages.len();
    let gauche = format!("Fabrication : {}", projet.nom);
    let droite = if projet.client.is_empty() { date.clone() } else { format!("{} – {}", projet.client, date) };
    for (i, p) in d.pages.iter_mut().enumerate() {
        let (l, h) = (p.largeur, p.hauteur);
        p.texte(MARGE, h - 30.0, 9.0, true, Align::Gauche, &gauche);
        p.texte(l - MARGE, h - 30.0, 9.0, false, Align::Droite, &droite);
        p.style(0.5, 0.0, 0.0, false);
        p.ligne(MARGE, h - 36.0, l - MARGE, h - 36.0);
        p.texte(l / 2.0, 20.0, 8.0, false, Align::Centre, &format!("Page {} / {n}", i + 1));
    }
    pdf::document(&d.pages, &format!("Fabrication : {}", projet.nom))
}

fn recapitulatif(d: &mut Doc, projet: &Projet, prefs: &Preferences, calculs: &[Calcul], date: &str) {
    d.titre("Fiche de fabrication");
    d.cles(&[
        ("Projet", projet.nom.clone()),
        ("Client", projet.client.clone()),
        ("Adresse", projet.adresse.clone()),
        ("Date", date.to_string()),
    ]);

    d.sous_titre("Sous-ensembles");
    let lignes: Vec<Vec<String>> = projet
        .sous_ensembles
        .iter()
        .map(|se| {
            vec![
                se.nom.clone(),
                se.type_volet.label().into(),
                se.essence.label().into(),
                format!("{} x {} x {}", mm(se.largeur_mm), mm(se.hauteur_mm), mm(se.epaisseur_mm)),
                se.vantaux.nb().to_string(),
                se.finition.label().into(),
            ]
        })
        .collect();
    d.tableau(
        &[
            col("Sous-ensemble", 110.0, Align::Gauche),
            col("Type", 70.0, Align::Gauche),
            col("Essence", 95.0, Align::Gauche),
            col("L x H x Ép. (mm)", 100.0, Align::Centre),
            col("Vantaux", 40.0, Align::Centre),
            col("Finition", 100.0, Align::Gauche),
        ],
        &lignes,
    );

    // Bois à commander, par essence et épaisseur brute
    let mut bois: Vec<(Essence, f32, usize, f32)> = Vec::new();
    for (se, c) in projet.sous_ensembles.iter().zip(calculs) {
        for x in &c.pieces {
            match bois.iter_mut().find(|b| b.0 == se.essence && (b.1 - x.epaisseur_brut).abs() < 0.05) {
                Some(b) => {
                    b.2 += x.nb;
                    b.3 += x.volume_brut_m3();
                }
                None => bois.push((se.essence, x.epaisseur_brut, x.nb, x.volume_brut_m3())),
            }
        }
    }
    bois.sort_by(|a, b| {
        a.0.label().cmp(b.0.label()).then(a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    });
    if !bois.is_empty() {
        d.sous_titre(&format!("Bois à commander (perte de {} % comprise)", nombre(prefs.perte_brut_pct, 0)));
        let perte = 1.0 + prefs.perte_brut_pct / 100.0;
        let mut lignes: Vec<Vec<String>> = bois
            .iter()
            .map(|(e, ep, nb, v)| {
                vec![
                    e.label().into(),
                    mm(*ep),
                    nb.to_string(),
                    nombre(*v, 4),
                    nombre(v * perte, 4),
                ]
            })
            .collect();
        let vol: f32 = bois.iter().map(|b| b.3).sum();
        lignes.push(vec![
            "Total".into(),
            String::new(),
            bois.iter().map(|b| b.2).sum::<usize>().to_string(),
            nombre(vol, 4),
            nombre(vol * perte, 4),
        ]);
        d.tableau(
            &[
                col("Essence", 160.0, Align::Gauche),
                col("Épaisseur brute (mm)", 110.0, Align::Centre),
                col("Nb de pièces", 80.0, Align::Droite),
                col("Volume brut (m³)", 80.0, Align::Droite),
                col("À commander (m³)", 85.0, Align::Droite),
            ],
            &lignes,
        );
    }

    // Quincaillerie du projet
    let somme = |f: fn(&Calcul) -> u32| calculs.iter().map(f).sum::<u32>();
    let mut q = quincaillerie(
        somme(|c| c.nb_gonds),
        somme(|c| c.nb_pentures),
        somme(|c| c.nb_arrets),
        somme(|c| c.nb_espagnolettes),
        somme(|c| c.nb_battements),
    );
    let mut pointes: Vec<(f32, usize, u32)> = Vec::new();
    for c in calculs.iter().filter(|c| c.nb_clous > 0) {
        match pointes.iter_mut().find(|p| (p.0 - c.longueur_clou_mm).abs() < 0.05) {
            Some(p) => {
                p.1 += c.nb_clous;
                p.2 += c.nb_boites_clous;
            }
            None => pointes.push((c.longueur_clou_mm, c.nb_clous, c.nb_boites_clous)),
        }
    }
    for (l, nb, boites) in pointes {
        q.push(("Pointes inox A2", format!("{nb} pointes de {} mm ({boites} boîte(s))", mm(l))));
    }
    if !q.is_empty() {
        d.sous_titre("Quincaillerie (total du projet)");
        d.cles(&q);
    }
}

fn quincaillerie(gonds: u32, pentures: u32, arrets: u32, espagnolettes: u32, battements: u32) -> Vec<(&'static str, String)> {
    [
        ("Gonds", gonds),
        ("Pentures", pentures),
        ("Arrêts", arrets),
        ("Espagnolettes", espagnolettes),
        ("Battements", battements),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .map(|(k, n)| (k, n.to_string()))
    .collect()
}

fn fiche_sous_ensemble(d: &mut Doc, se: &SousEnsemble, c: &Calcul, p: &Preferences) {
    d.titre(&se.nom);
    if let Some(err) = &c.erreur {
        d.paragraphe(err, 10.0, false);
        return;
    }
    for a in &c.avertissements {
        d.paragraphe(&format!("Attention : {a}"), 9.0, true);
    }

    d.sous_titre("Caractéristiques");
    let n = c.vantaux.len();
    let mut k: Vec<(&str, String)> = vec![
        ("Volet", format!("{} – {}", se.type_volet.label(), se.essence.label())),
        (
            "Tableau (L x H)",
            format!("{} x {} mm, épaisseur {} mm", mm(se.largeur_mm), mm(se.hauteur_mm), mm(se.epaisseur_mm)),
        ),
        (
            "Cintre",
            if se.avec_cintre { format!("flèche {} mm", mm(se.cintre_effectif())) } else { "sans".into() },
        ),
        (
            "Vantaux",
            format!(
                "{} : {n} x {} mm, hauteur {} mm",
                se.vantaux.label(),
                mm(c.vantaux[0].largeur_mm),
                mm(c.hauteur_vantail)
            ),
        ),
    ];
    if se.vantaux.battement() {
        let detail = if c.mi_bois {
            format!("{} (recouvrement {} mm)", se.battement.label(), mm(p.recouvrement_mi_bois_mm))
        } else {
            format!("{} (couvre-joint de {} mm)", se.battement.label(), mm(c.largeur_couvre_joint))
        };
        k.push(("Battement", detail));
    }
    k.push(("Jeux", format!("extérieur {} mm, battement {} mm", mm(c.jeu_exterieur), mm(c.jeu_battement))));
    k.push((
        "Lames",
        format!(
            "{} lames, largeur visible {} mm, jeu entre lames {} mm",
            c.nb_lames,
            mm(c.largeur_lame),
            nombre(c.jeu_entre_lames, 2)
        ),
    ));
    if c.emboiture {
        k.push(("Emboîture", format!("{} mm, lame rainurée en haut de chaque vantail", mm(c.emboiture_mm))));
    }
    k.push((
        "Humidité du bois",
        format!("{} % à la fabrication ({})", nombre(c.humidite_moyenne, 1), se.mois_fabrication.label()),
    ));
    k.push(("Finition", se.finition.label().into()));
    k.push(("Poids estimé", format!("{} kg", nombre(c.poids_kg, 1))));
    d.cles(&k);

    d.sous_titre("Liste de débit");
    let lignes: Vec<Vec<String>> = c
        .pieces
        .iter()
        .map(|x| {
            vec![
                x.libelle.clone(),
                x.genre.clone(),
                x.nb.to_string(),
                mm(x.longueur_fini),
                nombre(x.largeur_fini, 1),
                nombre(x.epaisseur_fini, 1),
                mm(x.longueur_brut),
                mm(x.largeur_brut),
                mm(x.epaisseur_brut),
            ]
        })
        .collect();
    d.tableau(
        &[
            col("Vantail", 62.0, Align::Gauche),
            col("Pièce", 100.0, Align::Gauche),
            col("Nb", 28.0, Align::Centre),
            col("Long. fini", 54.0, Align::Droite),
            col("Larg. fini", 54.0, Align::Droite),
            col("Ép. fini", 48.0, Align::Droite),
            col("Long. brut", 56.0, Align::Droite),
            col("Larg. brut", 56.0, Align::Droite),
            col("Ép. brut", 57.0, Align::Droite),
        ],
        &lignes,
    );
    d.paragraphe(
        &format!(
            "Cotes en mm. Total : {} pièces, volume brut {} m³, à commander {} m³ (perte de {} %).",
            c.pieces.iter().map(|x| x.nb).sum::<usize>(),
            nombre(c.volume_brut_m3, 4),
            nombre(c.volume_commande_m3, 4),
            nombre(p.perte_brut_pct, 0)
        ),
        8.5,
        false,
    );

    let mut q = quincaillerie(c.nb_gonds, c.nb_pentures, c.nb_arrets, c.nb_espagnolettes, c.nb_battements);
    if c.nb_clous > 0 {
        q.push((
            "Pointes inox A2",
            format!("{} pointes de {} mm ({} boîte(s))", c.nb_clous, mm(c.longueur_clou_mm), c.nb_boites_clous),
        ));
    }
    if !q.is_empty() {
        d.sous_titre("Quincaillerie");
        d.cles(&q);
    }

    d.sous_titre("Finition");
    if c.finition_detail.is_empty() {
        d.paragraphe("Sans finition.", 9.0, false);
    } else {
        for l in &c.finition_detail {
            d.paragraphe(&l.replace('.', ","), 9.0, false);
        }
    }
}

// ---------------------------------------------------------------------------
// Plans
// ---------------------------------------------------------------------------

/// Repère d'une vue : mm (origine en bas à gauche du tableau) -> points.
/// `miroir` : vue depuis l'intérieur, gauche et droite inversées.
struct Vue {
    ox: f32,
    oy: f32,
    s: f32,
    w: f32,
    h: f32,
    cintre: f32,
    miroir: bool,
}

impl Vue {
    fn x(&self, x: f32) -> f32 {
        self.ox + (if self.miroir { self.w - x } else { x }) * self.s
    }
    fn y(&self, y: f32) -> f32 {
        self.oy + y * self.s
    }
    fn pt(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x(x), self.y(y))
    }
    /// Haut du tableau à l'abscisse x (arc parabolique du cintre).
    fn haut(&self, x: f32) -> f32 {
        let t = (2.0 * x / self.w - 1.0).clamp(-1.0, 1.0);
        (self.h - self.cintre) + self.cintre * (1.0 - t * t)
    }
}

fn tick(p: &mut Page, x: f32, y: f32) {
    p.ligne(x - 2.5, y - 2.5, x + 2.5, y + 2.5);
}

fn cote_h(p: &mut Page, xa: f32, xb: f32, y: f32, txt: &str) {
    let (xa, xb) = (xa.min(xb), xa.max(xb));
    p.style(0.4, 0.0, 0.0, false);
    p.ligne(xa, y, xb, y);
    tick(p, xa, y);
    tick(p, xb, y);
    p.texte((xa + xb) / 2.0, y + 2.0, 7.0, false, Align::Centre, txt);
}

fn cote_v(p: &mut Page, x: f32, ya: f32, yb: f32, txt: &str) {
    p.style(0.4, 0.0, 0.0, false);
    p.ligne(x, ya, x, yb);
    tick(p, x, ya);
    tick(p, x, yb);
    p.texte_vertical(x - 2.0, (ya + yb) / 2.0, 7.0, txt);
}

/// Contour d'une zone de vantail entre xa et xb, du bas `y0` jusqu'à `haut(x)`.
fn contour_vantail(v: &Vue, xa: f32, xb: f32, y0: f32, haut: impl Fn(f32) -> f32) -> Vec<(f32, f32)> {
    let mut pts = vec![v.pt(xa, y0)];
    for i in 0..=24 {
        let x = xa + (xb - xa) * i as f32 / 24.0;
        pts.push(v.pt(x, haut(x)));
    }
    pts.push(v.pt(xb, y0));
    pts
}

fn tableau(page: &mut Page, v: &Vue) {
    let mut pts = vec![v.pt(0.0, 0.0)];
    for i in 0..=40 {
        let x = v.w * i as f32 / 40.0;
        pts.push(v.pt(x, v.haut(x)));
    }
    pts.push(v.pt(v.w, 0.0));
    page.style(0.6, 0.4, 0.9, false);
    page.polygone(&pts, true, true);
}

fn etiquette_vantail(page: &mut Page, v: &Vue, k: usize, charniere_gauche: bool, xc: f32, y: f32) {
    let gauche = charniere_gauche != v.miroir;
    let charniere = if gauche { "charnière à gauche" } else { "charnière à droite" };
    // fond blanc pour rester lisible par-dessus les joints
    let l = pdf::largeur_texte(charniere, 6.5, false) + 4.0;
    page.style(0.0, 1.0, 1.0, false);
    page.rect(v.x(xc) - l / 2.0, v.y(y) - 12.0, l, 22.0, true, false);
    page.texte(v.x(xc), v.y(y), 9.0, true, Align::Centre, &format!("V{}", k + 1));
    page.texte(v.x(xc), v.y(y) - 9.0, 6.5, false, Align::Centre, charniere);
}

/// Face extérieure : lames verticales, emboîture, cotes.
fn face_exterieure(page: &mut Page, v: &Vue, se: &SousEnsemble, c: &Calcul) {
    let jeu = c.jeu_exterieur;
    let emb = c.emboiture_mm;
    let gj = c.jeu_entre_lames;
    tableau(page, v);
    let top = |x: f32| (v.haut(x) - jeu).max(jeu + 1.0);
    let rail = |x: f32| (top(x) - emb).max(jeu + 1.0);
    for (k, vt) in c.vantaux.iter().enumerate() {
        let (x0, x1) = (vt.x0_mm, vt.x0_mm + vt.largeur_mm);
        page.style(0.8, 0.0, 1.0, false);
        page.polygone(&contour_vantail(v, x0, x1, jeu, top), true, true);
        let mut cum = 0.0;
        let nb = vt.lames.len();
        for (i, l) in vt.lames.iter().enumerate() {
            // largeur visible de la lame (sans le jeu)
            let bl = x0 + cum + if i > 0 { gj / 2.0 } else { 0.0 };
            let br = x0 + cum + l - if i + 1 < nb { gj / 2.0 } else { 0.0 };
            if (br - bl) * v.s >= 5.0 {
                page.texte_vertical(v.x((bl + br) / 2.0) + 2.1, v.y(jeu + c.hauteur_vantail * 0.22), 6.0, &mm(br - bl));
            }
            cum += l;
            if i + 1 < nb {
                let x = x0 + cum;
                page.style(0.35, 0.0, 0.0, false);
                page.ligne(v.x(x), v.y(jeu), v.x(x), v.y(if emb > 0.0 { rail(x) } else { top(x) }));
            }
        }
        if emb > 0.0 {
            let ligne: Vec<(f32, f32)> =
                (0..=24).map(|i| x0 + (x1 - x0) * i as f32 / 24.0).map(|x| v.pt(x, rail(x))).collect();
            page.style(0.7, 0.0, 0.0, false);
            page.polyligne(&ligne);
            if emb * v.s >= 7.0 {
                let xc = (x0 + x1) / 2.0;
                page.texte(v.x(xc), v.y(rail(xc) + emb / 2.0) - 2.0, 6.0, false, Align::Centre, "emboîture");
            }
        }
        etiquette_vantail(page, v, k, vt.charniere_gauche, (x0 + x1) / 2.0, jeu + c.hauteur_vantail * 0.62);
    }
    // couvre-joint rapporté : côté intérieur, en pointillés
    if c.rapporte {
        page.style(0.6, 0.0, 0.0, true);
        for k in 0..c.vantaux.len().saturating_sub(1) {
            let xj = (c.vantaux[k].x0_mm + c.vantaux[k].largeur_mm + c.vantaux[k + 1].x0_mm) / 2.0;
            let cj = c.largeur_couvre_joint / 2.0;
            page.polygone(&contour_vantail(v, xj - cj, xj + cj, jeu, top), false, true);
        }
    }
    cotes(page, v, se, c, &c.vantaux.iter().map(|vt| (vt.x0_mm, vt.x0_mm + vt.largeur_mm)).collect::<Vec<_>>());
}

/// Face intérieure des provençaux : lames horizontales, couvre-joint, cotes.
fn face_interieure(page: &mut Page, v: &Vue, se: &SousEnsemble, c: &Calcul, p: &Preferences) {
    let jeu = c.jeu_exterieur;
    let gj = c.jeu_entre_lames;
    let n = c.vantaux.len();
    let rec = if c.mi_bois { p.recouvrement_mi_bois_mm } else { 0.0 };
    tableau(page, v);
    let top = |x: f32| (v.haut(x) - jeu).max(jeu + 1.0);
    let mut etendues = Vec::new();
    for (k, vt) in c.vantaux.iter().enumerate() {
        // en mi-bois, la couche intérieure est décalée du recouvrement
        let xa = vt.x0_mm - if k > 0 { rec } else { 0.0 };
        let xb = vt.x0_mm + vt.largeur_mm - if k + 1 < n { rec } else { 0.0 };
        etendues.push((xa, xb));
        page.style(0.8, 0.0, 1.0, false);
        page.polygone(&contour_vantail(v, xa, xb, jeu, top), true, true);
        let mut cum = 0.0;
        let nb = vt.lames_h.len();
        for (i, l) in vt.lames_h.iter().enumerate() {
            let bas = jeu + cum + if i > 0 { gj / 2.0 } else { 0.0 };
            let haut = jeu + cum + l - if i + 1 < nb { gj / 2.0 } else { 0.0 };
            // étiquette près du bord gauche de la vue, à l'écart de l'étiquette du vantail
            let xl = if v.miroir { xb - (xb - xa) * 0.12 } else { xa + (xb - xa) * 0.12 };
            if (haut - bas) * v.s >= 7.0 && top(xl) > haut {
                page.texte(v.x(xl), v.y((bas + haut) / 2.0) - 2.2, 6.5, false, Align::Centre, &mm(haut - bas));
            }
            cum += l;
            if i + 1 < nb {
                // joint horizontal, limité par le cintre
                let y = jeu + cum;
                let dedans: Vec<f32> =
                    (0..=48).map(|j| xa + (xb - xa) * j as f32 / 48.0).filter(|x| top(*x) >= y).collect();
                if let (Some(a), Some(b)) = (dedans.first(), dedans.last()) {
                    page.style(0.35, 0.0, 0.0, false);
                    page.ligne(v.x(*a), v.y(y), v.x(*b), v.y(y));
                }
            }
        }
        etiquette_vantail(page, v, k, vt.charniere_gauche, (xa + xb) / 2.0, jeu + c.hauteur_vantail * 0.62);
    }
    if c.rapporte {
        page.style(0.6, 0.0, 0.8, false);
        for k in 0..n.saturating_sub(1) {
            let xj = (c.vantaux[k].x0_mm + c.vantaux[k].largeur_mm + c.vantaux[k + 1].x0_mm) / 2.0;
            let cj = c.largeur_couvre_joint / 2.0;
            page.polygone(&contour_vantail(v, xj - cj, xj + cj, jeu, top), true, true);
        }
    }
    cotes(page, v, se, c, &etendues);
}

/// Cotes communes : largeur de chaque vantail, largeur et hauteur du tableau,
/// flèche du cintre, hauteur des vantaux.
fn cotes(page: &mut Page, v: &Vue, se: &SousEnsemble, c: &Calcul, etendues: &[(f32, f32)]) {
    for (a, b) in etendues {
        cote_h(page, v.x(*a), v.x(*b), v.oy - 14.0, &mm(b - a));
    }
    cote_h(page, v.x(0.0), v.x(v.w), v.oy - 32.0, &format!("{} mm", mm(se.largeur_mm)));
    let (xg, xd) = (v.x(0.0).min(v.x(v.w)), v.x(0.0).max(v.x(v.w)));
    cote_v(page, xg - 14.0, v.y(0.0), v.y(v.h), &format!("{} mm", mm(se.hauteur_mm)));
    if v.cintre > 0.0 {
        cote_v(page, xg - 32.0, v.y(v.h - v.cintre), v.y(v.h), &format!("flèche {}", mm(v.cintre)));
    }
    let jeu = c.jeu_exterieur;
    cote_v(
        page,
        xd + 20.0,
        v.y(jeu),
        v.y(jeu + c.hauteur_vantail),
        &format!("vantail {}", mm(c.hauteur_vantail)),
    );
}

/// Plus grande échelle normalisée (1:N) qui tient dans `s_max` points par mm.
fn echelle(s_max: f32) -> u32 {
    [1, 2, 5, 10, 15, 20, 25, 30, 40, 50, 75, 100, 150, 200]
        .into_iter()
        .find(|n| PT_PAR_MM / *n as f32 <= s_max)
        .unwrap_or_else(|| (PT_PAR_MM / s_max.max(1e-4)).ceil() as u32)
}

fn plan(d: &mut Doc, se: &SousEnsemble, c: &Calcul, p: &Preferences) {
    d.nouvelle_page(A4_PAYSAGE);
    let (pw, ph) = A4_PAYSAGE;
    let deux_vues = c.provencal;
    // zone des dessins (cotes et titres de vue compris)
    let (zx, zy, zw, zh) = (MARGE, MARGE + 34.0, pw - 2.0 * MARGE, ph - ENTETE - 30.0 - (MARGE + 34.0));
    let nb_vues = if deux_vues { 2.0 } else { 1.0 };
    let ecart = 30.0;
    let bw = (zw - ecart * (nb_vues - 1.0)) / nb_vues;
    // marges autour du tableau : gauche (cotes de hauteur), droite, bas (cotes), haut (titre)
    let (mg, md, mb, mh) = (52.0, 40.0, 44.0, 24.0);
    let (aw, ah) = (bw - mg - md, zh - mb - mh);
    let (w, h) = (se.largeur_mm.max(1.0), se.hauteur_mm.max(1.0));
    let n = echelle((aw / w).min(ah / h));
    let s = PT_PAR_MM / n as f32;

    let page = d.page();
    page.texte(MARGE, ph - ENTETE - 14.0, 13.0, true, Align::Gauche, &format!("Plan : {}", se.nom));
    page.texte(
        pw - MARGE,
        ph - ENTETE - 14.0,
        10.0,
        false,
        Align::Droite,
        &format!("Échelle 1:{n} (impression A4 à 100 %)"),
    );
    for i in 0..nb_vues as usize {
        let bx = zx + i as f32 * (bw + ecart);
        let v = Vue {
            ox: bx + mg + (aw - w * s) / 2.0,
            oy: zy + mb + (ah - h * s) / 2.0,
            s,
            w,
            h,
            cintre: se.cintre_effectif(),
            miroir: i == 1,
        };
        let titre = if i == 0 { "Face extérieure" } else { "Face intérieure (vue de l'intérieur)" };
        page.texte(v.ox + w * s / 2.0, v.oy + h * s + 12.0, 10.0, true, Align::Centre, titre);
        if i == 0 {
            face_exterieure(page, &v, se, c);
        } else {
            face_interieure(page, &v, se, c, p);
        }
    }
    let mut legende = String::from(
        "Cotes en mm. Les nombres dans les lames sont les largeurs visibles (sans le jeu entre lames, ",
    );
    legende += &format!("{} mm).", nombre(c.jeu_entre_lames, 2));
    if c.rapporte {
        legende += if deux_vues {
            " Couvre-joint rapporté : grisé sur la face intérieure, en pointillés sur la face extérieure."
        } else {
            " Couvre-joint rapporté (côté intérieur) en pointillés."
        };
    }
    page.texte(MARGE, MARGE + 14.0, 7.5, false, Align::Gauche, &legende);
    page.texte(
        MARGE,
        MARGE + 4.0,
        7.5,
        false,
        Align::Gauche,
        &format!(
            "Jeu extérieur {} mm, jeu de battement {} mm. Vérifier l'échelle à la règle avant de relever une cote sur le papier.",
            mm(c.jeu_exterieur),
            mm(c.jeu_battement)
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echelles() {
        // 0,3 pt/mm : 1:10 vaut 0,283 pt/mm
        assert_eq!(echelle(0.3), 10);
        assert_eq!(echelle(PT_PAR_MM), 1);
    }

    #[test]
    fn fiche_generee() {
        let mut projet = Projet::default();
        projet.sous_ensembles.push(SousEnsemble::default());
        projet.sous_ensembles.push(SousEnsemble {
            type_volet: TypeVolet::SimpleCle,
            emboiture: true,
            avec_cintre: true,
            ..Default::default()
        });
        let pdf = fiche_fabrication(&projet, &Preferences::default());
        let s = String::from_utf8_lossy(&pdf);
        // récapitulatif + (fiche + plan) x 2
        assert!(s.contains("/Count 5"));
    }
}
