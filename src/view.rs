//! Vue de face (volet fermé, clic sur un vantail = ouverture) et coupe vue de
//! dessus alignée horizontalement, à l'échelle réelle, avec un détail agrandi
//! de l'emboîtement des lames.

use crate::calc::Calcul;
use crate::model::*;
use crate::prefs::Preferences;
use eframe::egui::{self, pos2, Color32, Painter, Pos2, Rect, Shape, Stroke};

fn couleur_bois(e: Essence) -> Color32 {
    match e {
        Essence::Exotique => Color32::from_rgb(140, 80, 50),
        Essence::PinDuNord => Color32::from_rgb(222, 184, 120),
        Essence::Chataignier => Color32::from_rgb(170, 120, 70),
    }
}

fn assombrir(c: Color32, f: f32) -> Color32 {
    Color32::from_rgb(
        (c.r() as f32 * f) as u8,
        (c.g() as f32 * f) as u8,
        (c.b() as f32 * f) as u8,
    )
}

/// Passage mm (repère tableau, origine en bas à gauche) -> pixels.
pub struct Geo {
    pub ox: f32,
    pub oy: f32,
    pub echelle: f32,
}

impl Geo {
    pub fn pt(&self, x_mm: f32, y_mm: f32) -> Pos2 {
        pos2(self.ox + x_mm * self.echelle, self.oy - y_mm * self.echelle)
    }
}

pub fn geometrie(zone: Rect, se: &SousEnsemble, calc: &Calcul, ouverts: &[bool]) -> Geo {
    // 60 mm de marge de chaque côté (arrêts, gonds), plus l'ouverture des vantaux
    let (mut eg, mut ed) = (60.0f32, 60.0f32);
    for (k, v) in calc.vantaux.iter().enumerate() {
        if ouverts.get(k).copied().unwrap_or(false) {
            if v.charniere_gauche {
                eg = eg.max(v.largeur_mm * 0.5 + 20.0);
            } else {
                ed = ed.max(v.largeur_mm * 0.5 + 20.0);
            }
        }
    }
    let w_tot = se.largeur_mm.max(1.0) + eg + ed;
    let dispo_h = (zone.height() - 36.0 - 70.0).max(50.0);
    let echelle = ((zone.width() - 80.0) / w_tot)
        .min(dispo_h / (se.hauteur_mm.max(1.0) * 1.08))
        .max(0.01);
    let y_c = zone.min.y + 36.0 + dispo_h / 2.0;
    Geo {
        ox: zone.center().x - w_tot * echelle / 2.0 + eg * echelle,
        oy: y_c + se.hauteur_mm * echelle / 2.0,
        echelle,
    }
}

/// Cote horizontale dont le texte est placé au-dessus de la ligne.
fn cote_h_haut(painter: &Painter, x0: f32, x1: f32, y: f32, txt: &str, col: Color32) {
    let st = Stroke::new(1.0_f32, col);
    painter.line_segment([pos2(x0, y), pos2(x1, y)], st);
    painter.line_segment([pos2(x0, y - 4.0), pos2(x0, y + 4.0)], st);
    painter.line_segment([pos2(x1, y - 4.0), pos2(x1, y + 4.0)], st);
    painter.text(
        pos2((x0 + x1) / 2.0, y - 4.0),
        egui::Align2::CENTER_BOTTOM,
        txt,
        egui::FontId::proportional(12.0),
        col,
    );
}

fn fmt_jeu(v: f32) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{:.0}", v)
    } else {
        format!("{:.1}", v)
    }
}

/// Jeux horizontaux de la face extérieure : (début, fin, libellé, est un jeu de battement).
/// Jeu extérieur aux deux extrémités du tableau, jeu de battement entre les vantaux.
fn jeux_horizontaux(calc: &Calcul, w: f32) -> Vec<(f32, f32, String, bool)> {
    let mut v = Vec::new();
    if let (Some(first), Some(last)) = (calc.vantaux.first(), calc.vantaux.last()) {
        v.push((0.0, first.x0_mm, format!("j. ext. {}", fmt_jeu(calc.jeu_exterieur)), false));
        for k in 0..calc.vantaux.len() - 1 {
            let fa = calc.vantaux[k].x0_mm + calc.vantaux[k].largeur_mm;
            let fb = calc.vantaux[k + 1].x0_mm;
            v.push((fa, fb, format!("j. bat. {}", fmt_jeu(calc.jeu_battement)), true));
        }
        v.push((last.x0_mm + last.largeur_mm, w, format!("j. ext. {}", fmt_jeu(calc.jeu_exterieur)), false));
    }
    v
}

fn cote_h(painter: &Painter, x0: f32, x1: f32, y: f32, txt: &str, col: Color32) {
    let st = Stroke::new(1.0_f32, col);
    painter.line_segment([pos2(x0, y), pos2(x1, y)], st);
    painter.line_segment([pos2(x0, y - 4.0), pos2(x0, y + 4.0)], st);
    painter.line_segment([pos2(x1, y - 4.0), pos2(x1, y + 4.0)], st);
    painter.text(
        pos2((x0 + x1) / 2.0, y + 4.0),
        egui::Align2::CENTER_TOP,
        txt,
        egui::FontId::proportional(12.0),
        col,
    );
}

fn cote_v(painter: &Painter, x: f32, y0: f32, y1: f32, txt: &str, col: Color32) {
    let st = Stroke::new(1.0_f32, col);
    painter.line_segment([pos2(x, y0), pos2(x, y1)], st);
    painter.line_segment([pos2(x - 4.0, y0), pos2(x + 4.0, y0)], st);
    painter.line_segment([pos2(x - 4.0, y1), pos2(x + 4.0, y1)], st);
    painter.text(
        pos2(x - 5.0, (y0 + y1) / 2.0),
        egui::Align2::RIGHT_CENTER,
        txt,
        egui::FontId::proportional(12.0),
        col,
    );
}

/// Dessine la vue de face avec la quincaillerie et les cotes finales ;
/// renvoie le rectangle écran de chaque vantail (pour le clic).
#[allow(clippy::too_many_arguments)]
pub fn face(
    painter: &Painter,
    zone: Rect,
    g: &Geo,
    se: &SousEnsemble,
    calc: &Calcul,
    ouverts: &[bool],
    cotes: bool,
    texte: Color32,
) -> Vec<Rect> {
    let w = se.largeur_mm.max(1.0);
    let h = se.hauteur_mm.max(1.0);
    let c = se.cintre_effectif();
    // hauteur du haut du tableau à l'abscisse x (arc parabolique)
    let haut = |x: f32| {
        let t = (2.0 * x / w - 1.0).clamp(-1.0, 1.0);
        (h - c) + c * (1.0 - t * t)
    };
    let bois = couleur_bois(se.essence);
    let trait_fonce = Stroke::new(1.5_f32, Color32::from_rgb(70, 45, 25));
    let fin = Stroke::new(1.0_f32, Color32::from_rgb(70, 45, 25));
    let metal = Color32::from_gray(35);
    let orange = Color32::from_rgb(210, 120, 30);

    // Tableau (ouverture dans le mur)
    let mut tab = vec![g.pt(0.0, 0.0)];
    for i in 0..=40 {
        let x = w * i as f32 / 40.0;
        tab.push(g.pt(x, haut(x)));
    }
    tab.push(g.pt(w, 0.0));
    painter.add(Shape::convex_polygon(tab, Color32::from_gray(55), Stroke::new(2.0_f32, Color32::GRAY)));

    painter.text(
        zone.min + egui::vec2(10.0, 4.0),
        egui::Align2::LEFT_TOP,
        "Vue de face (clic sur un vantail pour l'ouvrir / le fermer)",
        egui::FontId::proportional(13.0),
        texte,
    );

    if let Some(err) = &calc.erreur {
        painter.text(
            g.pt(w / 2.0, h / 2.0),
            egui::Align2::CENTER_CENTER,
            err,
            egui::FontId::proportional(16.0),
            Color32::LIGHT_RED,
        );
        return Vec::new();
    }

    let jeu = calc.jeu_exterieur;
    let emb = calc.emboiture_mm;
    let n = calc.vantaux.len();
    let nbg = calc.nb_gonds_par_vantail as usize;
    let hauteurs: Vec<f32> = (0..nbg)
        .map(|i| if nbg <= 1 { 0.5 } else { 0.12 + 0.76 * i as f32 / (nbg - 1) as f32 })
        .collect();
    let rayon = (7.0 * g.echelle).max(2.5);
    let mut zones = Vec::new();

    for (k, v) in calc.vantaux.iter().enumerate() {
        let x0 = v.x0_mm;
        let x1 = v.x0_mm + v.largeur_mm;
        let top = |x: f32| (haut(x) - jeu).max(jeu + 1.0);
        let rail = |x: f32| (top(x) - emb).max(jeu + 1.0);
        let ouvert = ouverts.get(k).copied().unwrap_or(false);
        let xh = if v.charniere_gauche { x0 } else { x1 };
        let d = if v.charniere_gauche { 1.0 } else { -1.0 };
        let jamb = if v.charniere_gauche { 0.0 } else { w };
        let len = (v.largeur_mm * 0.45).min(500.0);
        let cote_arret = if v.charniere_gauche { k } else { n - 1 - k };

        if !ouvert {
            let mut pts = vec![g.pt(x0, jeu)];
            for i in 0..=12 {
                let x = x0 + (x1 - x0) * i as f32 / 12.0;
                pts.push(g.pt(x, top(x)));
            }
            pts.push(g.pt(x1, jeu));
            painter.add(Shape::convex_polygon(pts, bois, trait_fonce));
            // lames verticales (arrêtées sous la lame d'emboîture)
            let mut cum = 0.0;
            for (i, l) in v.lames.iter().enumerate() {
                {
                    // largeur apparente de la lame (corps, sans le jeu)
                    let gj = calc.jeu_entre_lames;
                    let bl = x0 + cum + if i > 0 { gj / 2.0 } else { 0.0 };
                    let br = x0 + cum + l - if i + 1 < v.lames.len() { gj / 2.0 } else { 0.0 };
                    if (br - bl) * g.echelle >= 14.0 {
                        painter.text(
                            g.pt((bl + br) / 2.0, jeu + calc.hauteur_vantail * 0.3),
                            egui::Align2::CENTER_CENTER,
                            format!("{:.0}", br - bl),
                            egui::FontId::proportional(10.0),
                            Color32::from_gray(30),
                        );
                    }
                }
                cum += l;
                if i + 1 == v.lames.len() {
                    break;
                }
                let x = x0 + cum;
                let yh = if emb > 0.0 { rail(x) } else { top(x) };
                painter.line_segment([g.pt(x, jeu), g.pt(x, yh)], fin);
            }
            if emb > 0.0 {
                let ligne: Vec<Pos2> = (0..=12)
                    .map(|i| {
                        let x = x0 + (x1 - x0) * i as f32 / 12.0;
                        g.pt(x, rail(x))
                    })
                    .collect();
                painter.add(Shape::line(ligne, trait_fonce));
            }
            // pentures et gonds
            for f in &hauteurs {
                let y = (jeu + f * calc.hauteur_vantail).min(top(xh) - 40.0).max(jeu + 20.0);
                if se.pentures {
                    let pts = vec![
                        g.pt(xh, y - 30.0),
                        g.pt(xh + d * len, y - 12.0),
                        g.pt(xh + d * len, y + 12.0),
                        g.pt(xh, y + 30.0),
                    ];
                    painter.add(Shape::convex_polygon(pts, metal, Stroke::NONE));
                }
                painter.circle_filled(g.pt(jamb, y), rayon, metal);
            }
            zones.push(Rect::from_two_pos(g.pt(x0, jeu), g.pt(x1, top((x0 + x1) / 2.0))));
            if cotes {
                painter.text(
                    g.pt((x0 + x1) / 2.0, jeu + calc.hauteur_vantail * 0.35),
                    egui::Align2::CENTER_CENTER,
                    format!("{:.0} x {:.0}", v.largeur_mm, calc.hauteur_vantail),
                    egui::FontId::proportional(12.0),
                    Color32::from_rgb(40, 25, 10),
                );
            }
        } else {
            // Vantail ouvert : charnière côté tableau, bord libre projeté vers l'extérieur
            let sens = -d;
            let xf = xh + sens * v.largeur_mm * 0.5;
            let yt_h = top(xh);
            let ymid = (jeu + yt_h) / 2.0;
            let yb_f = ymid - (ymid - jeu) * 1.08;
            let yt_f = ymid + (yt_h - ymid) * 1.08;
            let pnt = |u: f32, t: f32| {
                let x = xh + (xf - xh) * u;
                let yb = jeu + (yb_f - jeu) * u;
                let yt = yt_h + (yt_f - yt_h) * u;
                g.pt(x, yb + (yt - yb) * t)
            };
            let hv = (yt_h - jeu).max(1.0);
            let interieur = assombrir(bois, 0.82);
            let pts = vec![pnt(0.0, 0.0), pnt(0.0, 1.0), pnt(1.0, 1.0), pnt(1.0, 0.0)];
            painter.add(Shape::convex_polygon(pts.clone(), interieur, trait_fonce));
            // face intérieure : lames horizontales (provençaux) ou verticales (clef)
            let mut cum = 0.0;
            if calc.provencal {
                for (i, l) in v.lames_h.iter().enumerate() {
                    {
                        let gj = calc.jeu_entre_lames;
                        let bl = cum + if i > 0 { gj / 2.0 } else { 0.0 };
                        let br = cum + l - if i + 1 < v.lames_h.len() { gj / 2.0 } else { 0.0 };
                        if (br - bl) * g.echelle >= 11.0 {
                            painter.text(
                                pnt(0.5, (bl + br) / 2.0 / calc.hauteur_vantail),
                                egui::Align2::CENTER_CENTER,
                                format!("{:.0}", br - bl),
                                egui::FontId::proportional(10.0),
                                Color32::from_gray(30),
                            );
                        }
                    }
                    cum += l;
                    if i + 1 == v.lames_h.len() {
                        break;
                    }
                    let t = cum / calc.hauteur_vantail;
                    painter.line_segment([pnt(0.0, t), pnt(1.0, t)], fin);
                }
            } else {
                let t_rail = if emb > 0.0 { 1.0 - emb / hv } else { 1.0 };
                for (i, l) in v.lames.iter().enumerate() {
                    {
                        let gj = calc.jeu_entre_lames;
                        let bl = cum + if i > 0 { gj / 2.0 } else { 0.0 };
                        let br = cum + l - if i + 1 < v.lames.len() { gj / 2.0 } else { 0.0 };
                        let fc = (bl + br) / 2.0 / v.largeur_mm;
                        let uc = if v.charniere_gauche { fc } else { 1.0 - fc };
                        if (br - bl) * g.echelle * 0.5 >= 14.0 {
                            painter.text(
                                pnt(uc, 0.3),
                                egui::Align2::CENTER_CENTER,
                                format!("{:.0}", br - bl),
                                egui::FontId::proportional(10.0),
                                Color32::from_gray(30),
                            );
                        }
                    }
                    cum += l;
                    if i + 1 == v.lames.len() {
                        break;
                    }
                    let f = cum / v.largeur_mm;
                    let u = if v.charniere_gauche { f } else { 1.0 - f };
                    painter.line_segment([pnt(u, 0.0), pnt(u, t_rail)], fin);
                }
                if emb > 0.0 {
                    painter.line_segment([pnt(0.0, t_rail), pnt(1.0, t_rail)], trait_fonce);
                }
            }
            for f in &hauteurs {
                let y = (jeu + f * calc.hauteur_vantail).min(yt_h - 40.0).max(jeu + 20.0);
                let t = (y - jeu) / hv;
                if se.pentures {
                    let u = len / v.largeur_mm;
                    let pts = vec![
                        pnt(0.0, t - 30.0 / hv),
                        pnt(u, t - 12.0 / hv),
                        pnt(u, t + 12.0 / hv),
                        pnt(0.0, t + 30.0 / hv),
                    ];
                    painter.add(Shape::convex_polygon(pts, metal, Stroke::NONE));
                }
                painter.circle_filled(g.pt(jamb, y), rayon, metal);
            }
            zones.push(Rect::from_points(&pts));
        }

        // arrêt (côté charnière, contre le mur)
        if se.arret {
            let xa = if v.charniere_gauche { -40.0 } else { w + 40.0 };
            let ya = 250.0 + 90.0 * cote_arret as f32;
            painter.rect_filled(Rect::from_two_pos(g.pt(xa - 9.0, ya), g.pt(xa + 9.0, ya + 60.0)), 1.0, orange);
        }
    }

    // battement entre les vantaux fermés
    if se.vantaux.battement() {
        for k in 0..n.saturating_sub(1) {
            let (o1, o2) = (
                ouverts.get(k).copied().unwrap_or(false),
                ouverts.get(k + 1).copied().unwrap_or(false),
            );
            if o1 || o2 {
                continue;
            }
            let fa = calc.vantaux[k].x0_mm + calc.vantaux[k].largeur_mm;
            let fb = calc.vantaux[k + 1].x0_mm;
            let xj = (fa + fb) / 2.0;
            let yh = (haut(xj) - jeu).max(jeu + 1.0);
            if calc.rapporte {
                let cj = calc.largeur_couvre_joint;
                painter.add(Shape::convex_polygon(
                    vec![
                        g.pt(xj - cj / 2.0, jeu),
                        g.pt(xj - cj / 2.0, yh),
                        g.pt(xj + cj / 2.0, yh),
                        g.pt(xj + cj / 2.0, jeu),
                    ],
                    assombrir(bois, 1.08),
                    trait_fonce,
                ));
            }
            painter.rect_filled(
                Rect::from_two_pos(g.pt(xj - 4.0, jeu + 30.0), g.pt(xj + 4.0, yh - 30.0)),
                0.0,
                Color32::from_gray(150),
            );
        }
    }

    if cotes {
        let y_bas = g.pt(0.0, 0.0).y;
        let x_gauche = g.pt(0.0, 0.0).x;
        for v in &calc.vantaux {
            cote_h(
                painter,
                g.pt(v.x0_mm, 0.0).x,
                g.pt(v.x0_mm + v.largeur_mm, 0.0).x,
                y_bas + 16.0,
                &format!("{:.0}", v.largeur_mm),
                texte,
            );
        }
        cote_h(painter, x_gauche, g.pt(w, 0.0).x, y_bas + 36.0, &format!("{:.0} mm", se.largeur_mm), texte);
        for (a, b, txt, _) in jeux_horizontaux(calc, w) {
            cote_h(painter, g.pt(a, 0.0).x, g.pt(b, 0.0).x, y_bas + 58.0, &txt, texte);
        }
        cote_v(painter, x_gauche - 26.0, y_bas, g.pt(0.0, h).y, &format!("{:.0} mm", se.hauteur_mm), texte);
    }
    painter.text(
        pos2(zone.min.x + 10.0, zone.max.y - 4.0),
        egui::Align2::LEFT_BOTTOM,
        "Gonds : ronds noirs | pentures : bandes noires | arrêts : orange | battement : barre grise",
        egui::FontId::proportional(11.0),
        texte,
    );
    zones
}

// ---------------------------------------------------------------------------
// Coupe horizontale (vue de dessus)
// ---------------------------------------------------------------------------

/// Paramètres de dessin de la coupe : x (mm) -> ox + x*s ; t (mm depuis la face
/// extérieure) -> yb - t*s. L'extérieur est en bas, l'intérieur en haut.
struct Coupe<'a> {
    painter: &'a Painter,
    ox: f32,
    yb: f32,
    s: f32,
    fond: Color32,
    bois: Color32,
    contour: Stroke,
}

impl Coupe<'_> {
    fn p(&self, x: f32, t: f32) -> Pos2 {
        pos2(self.ox + x * self.s, self.yb - t * self.s)
    }
    fn r(&self, xa: f32, xb: f32, t0: f32, t1: f32) -> Rect {
        Rect::from_min_max(self.p(xa, t1), self.p(xb, t0))
    }
    fn plein(&self, xa: f32, xb: f32, t0: f32, t1: f32) {
        self.painter.rect(self.r(xa, xb, t0, t1), 0.0, self.bois, self.contour);
    }
    fn vide(&self, xa: f32, xb: f32, t0: f32, t1: f32) {
        self.painter.rect_filled(self.r(xa, xb, t0, t1), 0.0, self.fond);
    }
    fn triangle_vide(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32)) {
        self.painter.add(Shape::convex_polygon(
            vec![self.p(a.0, a.1), self.p(b.0, b.1), self.p(c.0, c.1)],
            self.fond,
            Stroke::NONE,
        ));
    }
    fn contour(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|q| self.p(q.0, q.1)).collect();
        self.painter.add(Shape::closed_line(v, self.contour));
    }
}

/// Contour d'une lame à double profil (fers de toupie rainure + languette 6 mm,
/// chanfreins 45° sur les deux faces). Côté droit : languette côté extérieur,
/// rainure côté intérieur ; côté gauche : l'inverse (lame retournée).
#[allow(clippy::too_many_arguments)]
fn contour_clef(xl: f32, xr: f32, e: f32, c: f32, dg: f32, lg: f32, tl: f32, bord_g: bool, bord_d: bool) -> Vec<(f32, f32)> {
    let h = e / 2.0;
    let mut pts = Vec::new();
    pts.push((if bord_g { xl } else { xl + c }, 0.0));
    if bord_d {
        pts.push((xr, 0.0));
        pts.push((xr, e));
    } else {
        pts.extend([
            (xr - c, 0.0),
            (xr, c),
            (xr, h - tl),
            (xr + lg, h - tl),
            (xr + lg, h),
            (xr, h),
            (xr - dg, h),
            (xr - dg, h + tl),
            (xr, h + tl),
            (xr, e - c),
            (xr - c, e),
        ]);
    }
    if bord_g {
        pts.push((xl, e));
    } else {
        pts.extend([
            (xl + c, e),
            (xl, e - c),
            (xl, h + tl),
            (xl - lg, h + tl),
            (xl - lg, h),
            (xl, h),
            (xl + dg, h),
            (xl + dg, h - tl),
            (xl, h - tl),
            (xl, c),
        ]);
    }
    pts
}

/// Contour d'une lame provençale (couche de e mm) : languette d'un côté (sens `dir`),
/// rainure de l'autre, languette centrée dans l'épaisseur.
#[allow(clippy::too_many_arguments)]
fn contour_simple(xl: f32, xr: f32, e: f32, dg: f32, lg: f32, tl: f32, dir: f32, bord_g: bool, bord_d: bool) -> Vec<(f32, f32)> {
    let (a, b) = (e / 2.0 - tl / 2.0, e / 2.0 + tl / 2.0);
    // côté de la languette / côté de la rainure
    let (tongue_right, tongue_edge, groove_edge) = if dir >= 0.0 { (true, bord_d, bord_g) } else { (false, bord_g, bord_d) };
    let mut pts = vec![(xl, 0.0), (xr, 0.0)];
    // bord droit (de t=0 vers t=e)
    if !bord_d {
        if tongue_right {
            pts.extend([(xr, a), (xr + lg, a), (xr + lg, b), (xr, b)]);
        } else {
            pts.extend([(xr, a), (xr - dg, a), (xr - dg, b), (xr, b)]);
        }
    }
    pts.push((xr, e));
    pts.push((xl, e));
    // bord gauche (de t=e vers t=0)
    if !bord_g {
        if tongue_right {
            pts.extend([(xl, b), (xl + dg, b), (xl + dg, a), (xl, a)]);
        } else {
            pts.extend([(xl, b), (xl - lg, b), (xl - lg, a), (xl, a)]);
        }
    }
    let _ = (tongue_edge, groove_edge);
    pts
}

#[allow(clippy::too_many_arguments)]
fn coupe(
    painter: &Painter,
    ox: f32,
    yc: f32,
    s: f32,
    se: &SousEnsemble,
    calc: &Calcul,
    p: &Preferences,
    fond: Color32,
) {
    let e = se.epaisseur_mm;
    let cp = Coupe {
        painter,
        ox,
        yb: yc + e * s / 2.0,
        s,
        fond,
        bois: couleur_bois(se.essence),
        contour: Stroke::new(1.0_f32, Color32::from_rgb(70, 45, 25)),
    };
    let w = se.largeur_mm;
    let h = e / 2.0;
    let tl = p.epaisseur_languette_mm.min(e / 2.0);
    let lg = p.languette_mm;
    // la rainure a la profondeur de la languette ; le jeu vient de l'écart entre les lames
    let dg = lg;
    let gj = calc.jeu_entre_lames;
    let c = p.chanfrein_mm.min(e / 2.0 - 0.5).max(0.0);

    // jambages du tableau
    let mur = Color32::from_gray(110);
    painter.rect_filled(cp.r(-30.0, 0.0, -4.0, e + 4.0), 0.0, mur);
    painter.rect_filled(cp.r(w, w + 30.0, -4.0, e + 4.0), 0.0, mur);

    let n = calc.vantaux.len();
    for (k, v) in calc.vantaux.iter().enumerate() {
        // cellules (pas) puis corps de lame : on retire la moitié du jeu à chaque joint
        let mut segs = Vec::new();
        let mut xs = v.x0_mm;
        let nb = v.lames.len();
        for (i, l) in v.lames.iter().enumerate() {
            let bl = xs + if i > 0 { gj / 2.0 } else { 0.0 };
            let br = xs + l - if i + 1 < nb { gj / 2.0 } else { 0.0 };
            segs.push((bl, br));
            xs += l;
        }
        if calc.provencal {
            // couche extérieure : lames verticales, languettes vers l'extérieur du volet
            let dir = if v.charniere_gauche { -1.0 } else { 1.0 };
            let (t0, t1) = (h / 2.0 - tl / 2.0, h / 2.0 + tl / 2.0);
            for (bl, br) in &segs {
                cp.plein(*bl, *br, 0.0, h);
            }
            for (i, (bl, br)) in segs.iter().enumerate() {
                if dir >= 0.0 && i > 0 {
                    cp.vide(*bl, bl + dg, t0, t1);
                }
                if dir < 0.0 && i + 1 < nb {
                    cp.vide(br - dg, *br, t0, t1);
                }
            }
            for (i, (bl, br)) in segs.iter().enumerate() {
                let (bg, bd) = (i == 0, i + 1 == nb);
                if dir >= 0.0 && !bd {
                    cp.plein(*br, br + lg, t0, t1);
                }
                if dir < 0.0 && !bg {
                    cp.plein(bl - lg, *bl, t0, t1);
                }
                cp.contour(&contour_simple(*bl, *br, h, dg, lg, tl, dir, bg, bd));
            }
            // couche intérieure : lames horizontales vues en coupe
            cp.plein(v.x0_mm, v.x0_mm + v.largeur_mm, h, e);
        } else {
            for (bl, br) in &segs {
                cp.plein(*bl, *br, 0.0, e);
            }
            // chanfreins et rainures
            for (i, (bl, br)) in segs.iter().enumerate() {
                let (bg, bd) = (i == 0, i + 1 == nb);
                if !bd {
                    cp.triangle_vide((*br, 0.0), (br - c, 0.0), (*br, c));
                    cp.triangle_vide((*br, e), (br - c, e), (*br, e - c));
                    cp.vide(br - dg, *br, h, h + tl);
                }
                if !bg {
                    cp.triangle_vide((*bl, 0.0), (bl + c, 0.0), (*bl, c));
                    cp.triangle_vide((*bl, e), (bl + c, e), (*bl, e - c));
                    cp.vide(*bl, bl + dg, h - tl, h);
                }
            }
            // languettes puis contours
            for (i, (bl, br)) in segs.iter().enumerate() {
                let (bg, bd) = (i == 0, i + 1 == nb);
                if !bd {
                    cp.plein(*br, br + lg, h - tl, h);
                }
                if !bg {
                    cp.plein(bl - lg, *bl, h, h + tl);
                }
                cp.contour(&contour_clef(*bl, *br, e, c, dg, lg, tl, bg, bd));
            }
        }

        // largeur apparente de chaque lame verticale
        for (bl, br) in &segs {
            if (br - bl) * s >= 16.0 {
                let t_txt = if calc.provencal { h / 2.0 } else { e / 2.0 };
                cp.painter.text(
                    cp.p((bl + br) / 2.0, t_txt),
                    egui::Align2::CENTER_CENTER,
                    format!("{:.0}", br - bl),
                    egui::FontId::proportional(10.0),
                    Color32::from_gray(30),
                );
            }
        }
        // battement avec le vantail suivant
        if k + 1 < n {
            let fa = v.x0_mm + v.largeur_mm;
            let fb = calc.vantaux[k + 1].x0_mm;
            if calc.mi_bois {
                let rec = p.recouvrement_mi_bois_mm;
                cp.vide(fa - rec, fa + 0.01, h, e + 0.5);
                cp.painter.rect_stroke(cp.r(fa - rec, fa, 0.0, h), 0.0, cp.contour);
                cp.plein(fb - rec, fb, h, e);
            } else if calc.rapporte {
                let xj = (fa + fb) / 2.0;
                let cj = p.largeur_couvre_joint_mm;
                cp.plein(xj - cj / 2.0, xj + cj / 2.0, e, e * 1.5);
            }
        }
    }
}

/// Vue de dessus : coupe horizontale globale, zoomée (x1, x2 ou x3 par rapport à
/// la vue de face, dans la limite de la largeur disponible), proportions réelles.
#[allow(clippy::too_many_arguments)]
pub fn dessus(
    painter: &Painter,
    zone: Rect,
    g: &Geo,
    se: &SousEnsemble,
    calc: &Calcul,
    p: &Preferences,
    zoom: f32,
    texte: Color32,
    fond: Color32,
) {
    if calc.erreur.is_some() {
        return;
    }
    let w = se.largeur_mm;
    let s_max = (zone.width() - 80.0) / (w + 60.0);
    let s = (g.echelle * zoom.max(1.0)).min(s_max).max(0.01);
    painter.text(
        zone.min + egui::vec2(10.0, 4.0),
        egui::Align2::LEFT_TOP,
        format!("Vue de dessus (extérieur en bas), zoom x{:.1} par rapport à la vue de face", s / g.echelle),
        egui::FontId::proportional(13.0),
        texte,
    );
    // le tableau reste centré sur le même axe que la vue de face
    let centre_x = g.ox + w * g.echelle / 2.0;
    let ox = centre_x - w * s / 2.0;
    let e_px = se.epaisseur_mm * s;
    // en mi-bois, une rangée de cotes intérieures est ajoutée au-dessus de la coupe
    let mi_bois = calc.mi_bois && calc.vantaux.len() >= 2;
    let yc = zone.min.y + if mi_bois { 86.0 } else { 62.0 } + e_px / 2.0;
    coupe(painter, ox, yc, s, se, calc, p, fond);

    // cotes finales
    let px = |x_mm: f32| ox + x_mm * s;
    let y_bas = yc + e_px / 2.0 + 14.0;
    for v in &calc.vantaux {
        let txt = if mi_bois {
            format!("ext. {:.0}", v.largeur_mm)
        } else {
            format!("{:.0}", v.largeur_mm)
        };
        cote_h(painter, px(v.x0_mm), px(v.x0_mm + v.largeur_mm), y_bas, &txt, texte);
    }
    if mi_bois {
        // face intérieure : le recouvrement décale le début et la fin de chaque vantail
        let rec = p.recouvrement_mi_bois_mm;
        let n = calc.vantaux.len();
        let y_haut = yc - e_px / 2.0 - 12.0;
        for (k, v) in calc.vantaux.iter().enumerate() {
            let xi0 = v.x0_mm - if k > 0 { rec } else { 0.0 };
            let xi1 = v.x0_mm + v.largeur_mm - if k + 1 < n { rec } else { 0.0 };
            cote_h_haut(painter, px(xi0), px(xi1), y_haut, &format!("int. {:.0}", xi1 - xi0), texte);
        }
    }
    cote_h(painter, px(0.0), px(w), y_bas + 22.0, &format!("{:.0} mm", w), texte);
    // jeux sur la face extérieure (sous la coupe) et sur la face intérieure (au-dessus) ;
    // en mi-bois, le joint intérieur est décalé du recouvrement
    let decal = if mi_bois { p.recouvrement_mi_bois_mm } else { 0.0 };
    let y_jeu_int = yc - e_px / 2.0 - 12.0 - if mi_bois { 24.0 } else { 0.0 };
    for (a, b, txt, bat) in jeux_horizontaux(calc, w) {
        cote_h(painter, px(a), px(b), y_bas + 44.0, &txt, texte);
        let d = if bat { decal } else { 0.0 };
        cote_h_haut(painter, px(a - d), px(b - d), y_jeu_int, &txt, texte);
    }
    cote_v(
        painter,
        px(-30.0) - 8.0,
        yc + e_px / 2.0,
        yc - e_px / 2.0,
        &format!("{:.0}", se.epaisseur_mm),
        texte,
    );
}
