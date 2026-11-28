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
    let (mut eg, mut ed) = (0.0f32, 0.0f32);
    for (k, v) in calc.vantaux.iter().enumerate() {
        if ouverts.get(k).copied().unwrap_or(false) {
            if v.charniere_gauche {
                eg = eg.max(v.largeur_mm * 0.5);
            } else {
                ed = ed.max(v.largeur_mm * 0.5);
            }
        }
    }
    let marge = 30.0;
    let w_tot = se.largeur_mm.max(1.0) + eg + ed;
    let echelle = ((zone.width() - 2.0 * marge) / w_tot)
        .min((zone.height() - 2.0 * marge - 20.0) / (se.hauteur_mm.max(1.0) * 1.08))
        .max(0.01);
    Geo {
        ox: zone.center().x - w_tot * echelle / 2.0 + eg * echelle,
        oy: zone.center().y + se.hauteur_mm * echelle / 2.0,
        echelle,
    }
}

/// Dessine la vue de face ; renvoie le rectangle écran de chaque vantail (pour le clic).
pub fn face(
    painter: &Painter,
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

    // Tableau (ouverture dans le mur)
    let mut tab = vec![g.pt(0.0, 0.0)];
    for i in 0..=40 {
        let x = w * i as f32 / 40.0;
        tab.push(g.pt(x, haut(x)));
    }
    tab.push(g.pt(w, 0.0));
    painter.add(Shape::convex_polygon(tab, Color32::from_gray(55), Stroke::new(2.0_f32, Color32::GRAY)));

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
    let mut zones = Vec::new();
    for (k, v) in calc.vantaux.iter().enumerate() {
        let x0 = v.x0_mm;
        let x1 = v.x0_mm + v.largeur_mm;
        let top = |x: f32| (haut(x) - jeu).max(jeu + 1.0);
        let ouvert = ouverts.get(k).copied().unwrap_or(false);

        if !ouvert {
            // face extérieure : lames verticales (clef et provençaux)
            let mut pts = vec![g.pt(x0, jeu)];
            for i in 0..=12 {
                let x = x0 + (x1 - x0) * i as f32 / 12.0;
                pts.push(g.pt(x, top(x)));
            }
            pts.push(g.pt(x1, jeu));
            painter.add(Shape::convex_polygon(pts, bois, trait_fonce));
            let mut cum = 0.0;
            for (i, l) in v.lames.iter().enumerate() {
                cum += l;
                if i + 1 == v.lames.len() {
                    break;
                }
                let x = x0 + cum;
                painter.line_segment([g.pt(x, jeu), g.pt(x, top(x))], fin);
            }
            zones.push(Rect::from_two_pos(g.pt(x0, jeu), g.pt(x1, top((x0 + x1) / 2.0))));
        } else {
            // Vantail ouvert : charnière côté tableau, bord libre projeté vers l'extérieur
            let xh = if v.charniere_gauche { x0 } else { x1 };
            let sens = if v.charniere_gauche { -1.0 } else { 1.0 };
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
            let interieur = assombrir(bois, 0.82);
            let pts = vec![pnt(0.0, 0.0), pnt(0.0, 1.0), pnt(1.0, 1.0), pnt(1.0, 0.0)];
            painter.add(Shape::convex_polygon(pts.clone(), interieur, trait_fonce));
            // face intérieure : lames horizontales (provençaux) ou verticales (clef)
            let mut cum = 0.0;
            if calc.provencal {
                for (i, l) in v.lames_h.iter().enumerate() {
                    cum += l;
                    if i + 1 == v.lames_h.len() {
                        break;
                    }
                    let t = cum / calc.hauteur_vantail;
                    painter.line_segment([pnt(0.0, t), pnt(1.0, t)], fin);
                }
            } else {
                for (i, l) in v.lames.iter().enumerate() {
                    cum += l;
                    if i + 1 == v.lames.len() {
                        break;
                    }
                    let f = cum / v.largeur_mm;
                    let u = if v.charniere_gauche { f } else { 1.0 - f };
                    painter.line_segment([pnt(u, 0.0), pnt(u, 1.0)], fin);
                }
            }
            if se.emboiture && !calc.provencal {
                let band = Color32::from_rgb(120, 80, 45);
                let emb = calc
                    .pieces
                    .iter()
                    .find(|p| p.libelle.contains("emboîtures"))
                    .map(|p| p.largeur_fini)
                    .unwrap_or(80.0);
                let et = emb / calc.hauteur_vantail;
                let quad = |t0: f32, t1: f32| vec![pnt(0.0, t0), pnt(0.0, t1), pnt(1.0, t1), pnt(1.0, t0)];
                painter.add(Shape::convex_polygon(quad(0.0, et), band, fin));
                painter.add(Shape::convex_polygon(quad(1.0 - et, 1.0), band, fin));
            }
            zones.push(Rect::from_points(&pts));
        }
    }

    if cotes {
        let f = egui::FontId::proportional(14.0);
        painter.text(
            g.pt(w / 2.0, 0.0) + egui::vec2(0.0, 8.0),
            egui::Align2::CENTER_TOP,
            format!("{:.0} mm", se.largeur_mm),
            f.clone(),
            texte,
        );
        painter.text(
            g.pt(0.0, h / 2.0) - egui::vec2(8.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            format!("{:.0} mm", se.hauteur_mm),
            f,
            texte,
        );
    }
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
    let dg = lg + calc.jeu_entre_lames;
    let c = p.chanfrein_mm.min(e / 2.0 - 0.5).max(0.0);

    // jambages du tableau
    let mur = Color32::from_gray(110);
    painter.rect_filled(cp.r(-30.0, 0.0, -4.0, e + 4.0), 0.0, mur);
    painter.rect_filled(cp.r(w, w + 30.0, -4.0, e + 4.0), 0.0, mur);

    let n = calc.vantaux.len();
    for (k, v) in calc.vantaux.iter().enumerate() {
        // positions des lames verticales
        let mut segs = Vec::new();
        let mut xs = v.x0_mm;
        for l in &v.lames {
            segs.push((xs, xs + l));
            xs += l;
        }
        let nb = segs.len();
        if calc.provencal {
            // couche extérieure : lames verticales, languettes vers l'extérieur du volet
            let dir = if v.charniere_gauche { -1.0 } else { 1.0 };
            for (i, (xl, xr)) in segs.iter().enumerate() {
                cp.plein(*xl, *xr, 0.0, h);
                let _ = i;
            }
            for (i, (xl, xr)) in segs.iter().enumerate() {
                let (bg, bd) = (i == 0, i + 1 == nb);
                // rainure
                if dir >= 0.0 && !bg {
                    cp.vide(*xl, xl + dg, h / 2.0 - tl / 2.0, h / 2.0 + tl / 2.0);
                }
                if dir < 0.0 && !bd {
                    cp.vide(xr - dg, *xr, h / 2.0 - tl / 2.0, h / 2.0 + tl / 2.0);
                }
            }
            for (i, (xl, xr)) in segs.iter().enumerate() {
                let (bg, bd) = (i == 0, i + 1 == nb);
                if dir >= 0.0 && !bd {
                    cp.plein(*xr, xr + lg, h / 2.0 - tl / 2.0, h / 2.0 + tl / 2.0);
                }
                if dir < 0.0 && !bg {
                    cp.plein(xl - lg, *xl, h / 2.0 - tl / 2.0, h / 2.0 + tl / 2.0);
                }
                cp.contour(&contour_simple(*xl, *xr, h, dg, lg, tl, dir, bg, bd));
            }
            // couche intérieure : lames horizontales vues en coupe
            cp.plein(v.x0_mm, v.x0_mm + v.largeur_mm, h, e);
        } else {
            for (xl, xr) in &segs {
                cp.plein(*xl, *xr, 0.0, e);
            }
            // chanfreins et rainures
            for (i, (xl, xr)) in segs.iter().enumerate() {
                let (bg, bd) = (i == 0, i + 1 == nb);
                if !bd {
                    cp.triangle_vide((*xr, 0.0), (xr - c, 0.0), (*xr, c));
                    cp.triangle_vide((*xr, e), (xr - c, e), (*xr, e - c));
                    cp.vide(xr - dg, *xr, h, h + tl);
                }
                if !bg {
                    cp.triangle_vide((*xl, 0.0), (xl + c, 0.0), (*xl, c));
                    cp.triangle_vide((*xl, e), (xl + c, e), (*xl, e - c));
                    cp.vide(*xl, xl + dg, h - tl, h);
                }
            }
            // languettes puis contours
            for (i, (xl, xr)) in segs.iter().enumerate() {
                let (bg, bd) = (i == 0, i + 1 == nb);
                if !bd {
                    cp.plein(*xr, xr + lg, h - tl, h);
                }
                if !bg {
                    cp.plein(xl - lg, *xl, h, h + tl);
                }
                cp.contour(&contour_clef(*xl, *xr, e, c, dg, lg, tl, bg, bd));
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

/// Zone du bas : coupe à l'échelle réelle alignée sur la vue de face, puis
/// détail agrandi autour de `detail_x` (mm). Renvoie le rectangle de la bande
/// alignée (pour choisir le point du détail au clic).
#[allow(clippy::too_many_arguments)]
pub fn dessus(
    painter: &Painter,
    zone: Rect,
    g: &Geo,
    se: &SousEnsemble,
    calc: &Calcul,
    p: &Preferences,
    detail_x: Option<f32>,
    texte: Color32,
    fond: Color32,
) -> Rect {
    painter.text(
        zone.min + egui::vec2(10.0, 4.0),
        egui::Align2::LEFT_TOP,
        "Vue de dessus, échelle réelle (extérieur en bas) : clic pour choisir le détail",
        egui::FontId::proportional(13.0),
        texte,
    );
    let e_px = se.epaisseur_mm * g.echelle;
    let yc = zone.min.y + 30.0 + e_px / 2.0 + 6.0;
    let bande = Rect::from_min_max(
        pos2(zone.min.x, yc - e_px / 2.0 - 12.0),
        pos2(zone.max.x, yc + e_px / 2.0 + 12.0),
    );
    if calc.erreur.is_some() {
        return bande;
    }
    coupe(painter, g.ox, yc, g.echelle, se, calc, p, fond);

    // point du détail : par défaut le premier joint entre lames
    let w = se.largeur_mm;
    let x_det = detail_x.unwrap_or_else(|| {
        calc.vantaux
            .first()
            .map(|v| v.x0_mm + v.lames.first().copied().unwrap_or(0.0))
            .unwrap_or(w / 2.0)
    });
    let x_det = x_det.clamp(0.0, w);
    painter.line_segment(
        [
            pos2(g.ox + x_det * g.echelle, bande.min.y + 4.0),
            pos2(g.ox + x_det * g.echelle, bande.max.y - 4.0),
        ],
        Stroke::new(1.0_f32, Color32::LIGHT_RED),
    );

    // détail agrandi
    let hauteur_dispo = zone.max.y - bande.max.y - 34.0;
    if hauteur_dispo > 60.0 {
        let largeur_box = (zone.width() - 40.0).min(420.0);
        let boite = Rect::from_center_size(
            pos2(zone.center().x, bande.max.y + 26.0 + hauteur_dispo / 2.0),
            egui::vec2(largeur_box, hauteur_dispo),
        );
        let span_mm = 90.0;
        let zoom = (boite.width() / span_mm).min(boite.height() * 0.8 / se.epaisseur_mm.max(1.0) / 1.5);
        painter.rect_filled(boite, 2.0, fond);
        painter.rect_stroke(boite, 2.0, Stroke::new(1.0_f32, Color32::GRAY));
        painter.text(
            boite.left_top() - egui::vec2(0.0, 2.0),
            egui::Align2::LEFT_BOTTOM,
            format!("Détail agrandi x{:.1} autour de x = {:.0} mm", zoom / g.echelle, x_det),
            egui::FontId::proportional(13.0),
            texte,
        );
        let sous = painter.with_clip_rect(boite.shrink(1.0));
        coupe(
            &sous,
            boite.center().x - x_det * zoom,
            boite.center().y,
            zoom,
            se,
            calc,
            p,
            fond,
        );
    }
    bande
}
