//! Écriture PDF minimale : pages vectorielles, polices standard Helvetica
//! (encodage WinAnsi : accents français, €, œ). Unités : points (1 pt = 0,3528 mm),
//! origine en bas à gauche de la page.

pub const A4_PORTRAIT: (f32, f32) = (595.28, 841.89);
pub const A4_PAYSAGE: (f32, f32) = (841.89, 595.28);
/// Points par millimètre sur le papier.
pub const PT_PAR_MM: f32 = 72.0 / 25.4;

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Gauche,
    Centre,
    Droite,
}

pub struct Page {
    pub largeur: f32,
    pub hauteur: f32,
    ops: String,
}

/// Code WinAnsi d'un caractère (`?` s'il n'existe pas dans l'encodage).
fn code_winansi(ch: char) -> u8 {
    match ch as u32 {
        0x20..=0x7E | 0xA0..=0xFF => ch as u32 as u8,
        _ => match ch {
            '€' => 0x80,
            '‚' => 0x82,
            '„' => 0x84,
            '…' => 0x85,
            'Œ' => 0x8C,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '•' => 0x95,
            '–' => 0x96,
            '—' => 0x97,
            'œ' => 0x9C,
            'Ÿ' => 0x9F,
            '\u{202F}' | '\u{2009}' | '\t' => b' ',
            _ => b'?',
        },
    }
}

/// Chaîne littérale PDF « (…) » encodée en WinAnsi.
fn chaine(s: &str) -> String {
    let mut out = String::from("(");
    for ch in s.chars() {
        let b = code_winansi(ch);
        match b {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(b as char);
            }
            0x20..=0x7E => out.push(b as char),
            _ => out += &format!("\\{b:03o}"),
        }
    }
    out.push(')');
    out
}

/// Largeurs Helvetica (1/1000 em) des caractères 32 à 126.
const LARGEURS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, // espace à /
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, // 0 à 9
    278, 278, 584, 584, 584, 556, 1015, // : à @
    667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722,
    667, 944, 667, 667, 611, // A à Z
    278, 278, 278, 469, 556, 333, // [ à `
    556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556,
    500, 722, 500, 500, 500, // a à z
    334, 260, 334, 584, // { à ~
];

/// Largeur approximative du texte en points (exacte pour l'ASCII en Helvetica).
pub fn largeur_texte(s: &str, taille: f32, gras: bool) -> f32 {
    let mut total = 0.0;
    for ch in s.chars() {
        let base = match ch as u32 {
            32..=126 => LARGEURS[ch as usize - 32] as f32,
            _ => match ch {
                'œ' | 'Œ' => 944.0,
                'Æ' | 'æ' => 889.0,
                c if c.is_uppercase() => 667.0,
                _ => 556.0,
            },
        };
        let k = if gras && !ch.is_ascii_digit() { 1.07 } else { 1.0 };
        total += base * k;
    }
    total * taille / 1000.0
}

impl Page {
    pub fn new((largeur, hauteur): (f32, f32)) -> Self {
        Self { largeur, hauteur, ops: String::new() }
    }

    pub fn texte(&mut self, x: f32, y: f32, taille: f32, gras: bool, align: Align, s: &str) {
        let w = largeur_texte(s, taille, gras);
        let x = match align {
            Align::Gauche => x,
            Align::Centre => x - w / 2.0,
            Align::Droite => x - w,
        };
        let police = if gras { "F2" } else { "F1" };
        self.ops += &format!(
            "q 0 g BT /{police} {taille:.2} Tf {x:.2} {y:.2} Td {} Tj ET Q\n",
            chaine(s)
        );
    }

    /// Texte tourné de 90° (lecture de bas en haut), centré sur (x, y).
    pub fn texte_vertical(&mut self, x: f32, y: f32, taille: f32, s: &str) {
        let w = largeur_texte(s, taille, false);
        self.ops += &format!(
            "q 0 g BT /F1 {taille:.2} Tf 0 1 -1 0 {x:.2} {:.2} Tm {} Tj ET Q\n",
            y - w / 2.0,
            chaine(s)
        );
    }

    /// Épaisseur de trait, gris du trait (0 = noir), gris du remplissage, pointillés.
    pub fn style(&mut self, epaisseur: f32, gris_trait: f32, gris_fond: f32, tirets: bool) {
        let d = if tirets { "[3 2] 0 d" } else { "[] 0 d" };
        self.ops += &format!("{epaisseur:.2} w {gris_trait:.2} G {gris_fond:.2} g {d}\n");
    }

    pub fn ligne(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.ops += &format!("{x0:.2} {y0:.2} m {x1:.2} {y1:.2} l S\n");
    }

    pub fn polyligne(&mut self, pts: &[(f32, f32)]) {
        self.chemin(pts);
        self.ops += "S\n";
    }

    /// Polygone fermé : rempli et/ou contourné avec le style courant.
    pub fn polygone(&mut self, pts: &[(f32, f32)], remplir: bool, contour: bool) {
        if pts.len() < 2 || !(remplir || contour) {
            return;
        }
        self.chemin(pts);
        self.ops += match (remplir, contour) {
            (true, true) => "b\n",
            (true, false) => "h f\n",
            _ => "s\n",
        };
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, remplir: bool, contour: bool) {
        self.polygone(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], remplir, contour);
    }

    fn chemin(&mut self, pts: &[(f32, f32)]) {
        for (i, (x, y)) in pts.iter().enumerate() {
            self.ops += &format!("{x:.2} {y:.2} {}\n", if i == 0 { "m" } else { "l" });
        }
    }
}

/// Assemble le fichier PDF.
pub fn document(pages: &[Page], titre: &str) -> Vec<u8> {
    let mut objets: Vec<String> = Vec::new();
    let n = pages.len();
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 6 + 2 * i)).collect();
    objets.push("<< /Type /Catalog /Pages 2 0 R >>".into());
    objets.push(format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")));
    objets.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into());
    objets.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".into());
    objets.push(format!("<< /Title {} /Producer (Volets) >>", chaine(titre)));
    for (i, p) in pages.iter().enumerate() {
        objets.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
            p.largeur,
            p.hauteur,
            7 + 2 * i
        ));
        objets.push(format!("<< /Length {} >>\nstream\n{}endstream", p.ops.len(), p.ops));
    }

    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objets.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objets.len() + 1).as_bytes());
    for o in offsets {
        out.extend(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objets.len() + 1
        )
        .as_bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodage() {
        assert_eq!(chaine("a(b)"), "(a\\(b\\))");
        assert_eq!(chaine("é€œ"), "(\\351\\200\\234)");
    }

    #[test]
    fn largeur_chiffres() {
        assert!((largeur_texte("100", 10.0, false) - 16.68).abs() < 0.01);
    }

    #[test]
    fn structure() {
        let mut p = Page::new(A4_PORTRAIT);
        p.texte(10.0, 10.0, 12.0, false, Align::Gauche, "Débit");
        let d = document(&[p], "Test");
        let s = String::from_utf8_lossy(&d);
        assert!(s.starts_with("%PDF-1.4"));
        assert!(s.contains("/Count 1"));
        assert!(s.trim_end().ends_with("%%EOF"));
    }
}
