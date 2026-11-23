//! Représentation visuelle d'un sous-ensemble (vue de face, simplifiée).

use crate::model::*;
use eframe::egui::{self, pos2, Color32, Painter, Rect, Stroke};

fn couleur_bois(e: Essence) -> Color32 {
    match e {
        Essence::Exotique => Color32::from_rgb(140, 80, 50),
        Essence::PinDuNord => Color32::from_rgb(222, 184, 120),
        Essence::Chataignier => Color32::from_rgb(170, 120, 70),
    }
}

pub fn dessiner(painter: &Painter, zone: Rect, se: &SousEnsemble, cotes: bool, texte: Color32) {
    let w = se.largeur_mm.max(1.0);
    let h = se.hauteur_mm.max(1.0);
    let c = se.cintre_effectif();
    let marge = 40.0;
    let echelle = ((zone.width() - 2.0 * marge) / w)
        .min((zone.height() - 2.0 * marge) / h)
        .max(0.01);
    let lpx = w * echelle;
    let hpx = h * echelle;
    let origine = pos2(zone.center().x - lpx / 2.0, zone.center().y + hpx / 2.0);
    let pt = |x: f32, y: f32| pos2(origine.x + x * echelle, origine.y - y * echelle);
    // hauteur du haut du tableau à l'abscisse x (arc parabolique)
    let haut = |x: f32| {
        let t = 2.0 * x / w - 1.0;
        (h - c) + c * (1.0 - t * t)
    };

    let fill = couleur_bois(se.essence);
    let trait_fonce = Stroke::new(1.5, Color32::from_rgb(70, 45, 25));
    let n = se.vantaux.nb();

    for k in 0..n {
        let x0 = w * k as f32 / n as f32;
        let x1 = w * (k + 1) as f32 / n as f32;
        let mut pts = vec![pt(x0, 0.0)];
        for i in 0..=12 {
            let x = x0 + (x1 - x0) * i as f32 / 12.0;
            pts.push(pt(x, haut(x)));
        }
        pts.push(pt(x1, 0.0));
        painter.add(egui::Shape::convex_polygon(pts, fill, trait_fonce));

        let haut_min = haut(x0).min(haut(x1)) - 20.0;
        match se.type_volet {
            TypeVolet::Persienne => {
                let mut y = 30.0;
                while y < haut_min {
                    painter.line_segment([pt(x0 + 15.0, y), pt(x1 - 15.0, y)], Stroke::new(1.0, trait_fonce.color));
                    y += 35.0;
                }
            }
            TypeVolet::Provencal => {
                for y in [h * 0.12, h * 0.5, (h * 0.88).min(haut_min)] {
                    painter.line_segment([pt(x0, y), pt(x1, y)], Stroke::new(1.0, trait_fonce.color));
                }
            }
            TypeVolet::SimpleCle => {
                let nb = ((x1 - x0) / 120.0).max(1.0) as usize;
                for j in 1..nb {
                    let x = x0 + (x1 - x0) * j as f32 / nb as f32;
                    painter.line_segment([pt(x, 0.0), pt(x, haut(x))], Stroke::new(1.0, trait_fonce.color));
                }
            }
        }
    }

    if cotes {
        let f = egui::FontId::proportional(14.0);
        painter.text(
            pt(w / 2.0, 0.0) + egui::vec2(0.0, 8.0),
            egui::Align2::CENTER_TOP,
            format!("{:.0} mm", se.largeur_mm),
            f.clone(),
            texte,
        );
        painter.text(
            pt(0.0, h / 2.0) - egui::vec2(8.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            format!("{:.0} mm", se.hauteur_mm),
            f,
            texte,
        );
    }
}
