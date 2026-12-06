//! Devis au format OpenDocument (classeur .ods).
//!
//! Feuille « Devis » : nom du projet, client, puis une ligne par sous-ensemble
//! (dimensions, prix d'achat, prix de vente, pose, bénéfice) et les totaux.
//! Feuille « Détail » : décomposition des achats et de la main-d'œuvre.
//! Les totaux sont des formules : ils se recalculent si une valeur est modifiée.

use super::{aujourd_hui, date_texte, euros, nombre, zip};
use crate::calc;
use crate::model::Projet;
use crate::prefs::Preferences;

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Lettre de colonne (0 = A), jusqu'à 26 colonnes.
fn col(i: usize) -> char {
    (b'A' + i as u8) as char
}

#[derive(Clone)]
enum Cell {
    Vide,
    Texte(String, &'static str),
    /// valeur, nombre de décimales
    Nombre(f32, usize),
    Euros(f32, &'static str),
    /// formule OpenFormula, valeur précalculée, style
    Formule(String, f32, &'static str),
}

fn texte(s: impl Into<String>) -> Cell {
    Cell::Texte(s.into(), "")
}

fn gras(s: impl Into<String>) -> Cell {
    Cell::Texte(s.into(), "ce_gras")
}

impl Cell {
    fn rendre(&self) -> String {
        let style = |s: &str| {
            if s.is_empty() {
                String::new()
            } else {
                format!(" table:style-name=\"{s}\"")
            }
        };
        match self {
            Cell::Vide => "<table:table-cell/>".into(),
            Cell::Texte(t, s) => format!(
                "<table:table-cell{} office:value-type=\"string\"><text:p>{}</text:p></table:table-cell>",
                style(s),
                xml(t)
            ),
            Cell::Nombre(v, d) => format!(
                "<table:table-cell table:style-name=\"ce_n{d}\" office:value-type=\"float\" office:value=\"{v}\"><text:p>{}</text:p></table:table-cell>",
                nombre(*v, *d)
            ),
            Cell::Euros(v, s) => format!(
                "<table:table-cell{} office:value-type=\"currency\" office:currency=\"EUR\" office:value=\"{:.2}\"><text:p>{}</text:p></table:table-cell>",
                style(if s.is_empty() { "ce_eur" } else { s }),
                v,
                euros(*v)
            ),
            Cell::Formule(f, v, s) => format!(
                "<table:table-cell{} table:formula=\"of:={}\" office:value-type=\"currency\" office:currency=\"EUR\" office:value=\"{:.2}\"><text:p>{}</text:p></table:table-cell>",
                style(if s.is_empty() { "ce_eur" } else { s }),
                xml(f),
                v,
                euros(*v)
            ),
        }
    }
}

struct Feuille {
    nom: String,
    largeurs_cm: Vec<f32>,
    lignes: Vec<(Option<&'static str>, Vec<Cell>)>,
}

impl Feuille {
    fn new(nom: &str, largeurs_cm: &[f32]) -> Self {
        Self { nom: nom.into(), largeurs_cm: largeurs_cm.to_vec(), lignes: Vec::new() }
    }
    /// Ajoute une ligne et renvoie son numéro (1 = première ligne du tableur).
    fn ligne(&mut self, cells: Vec<Cell>) -> usize {
        self.lignes.push((None, cells));
        self.lignes.len()
    }
    fn entete(&mut self, titres: &[&str]) -> usize {
        let cells = titres.iter().map(|t| Cell::Texte(t.to_string(), "ce_entete")).collect();
        self.lignes.push((Some("ro_entete"), cells));
        self.lignes.len()
    }
    fn rendre(&self, styles_col: &mut Vec<String>) -> String {
        let mut s = format!("<table:table table:name=\"{}\">", xml(&self.nom));
        for l in &self.largeurs_cm {
            let nom = format!("co_{}", (l * 100.0).round() as u32);
            if !styles_col.contains(&nom) {
                styles_col.push(nom.clone());
            }
            s += &format!("<table:table-column table:style-name=\"{nom}\"/>");
        }
        for (style, cells) in &self.lignes {
            match style {
                Some(st) => s += &format!("<table:table-row table:style-name=\"{st}\">"),
                None => s += "<table:table-row>",
            }
            if cells.is_empty() {
                s += "<table:table-cell/>";
            }
            for c in cells {
                s += &c.rendre();
            }
            s += "</table:table-row>";
        }
        s + "</table:table>"
    }
}

/// Données d'un sous-ensemble pour le devis ; `None` si le calcul n'est pas disponible.
struct Ligne {
    achats: f32,
    bois: f32,
    quincaillerie: f32,
    finition: f32,
    vente_fourniture: f32,
    heures: f32,
    main_oeuvre: f32,
    vente_volet: f32,
    heures_pose: f32,
    pose: f32,
    benefice: f32,
}

pub fn devis(projet: &Projet, p: &Preferences) -> Vec<u8> {
    let date = aujourd_hui();
    let lignes: Vec<Option<Ligne>> = projet
        .sous_ensembles
        .iter()
        .map(|se| {
            let c = calc::calculer(se, p);
            c.erreur.is_none().then(|| Ligne {
                achats: c.achats(),
                bois: c.cout_bois,
                quincaillerie: c.cout_quincaillerie,
                finition: c.cout_finition,
                vente_fourniture: c.vente_fourniture(p),
                heures: c.heures,
                main_oeuvre: c.cout_main_oeuvre,
                vente_volet: c.vente_volet(p),
                heures_pose: c.heures_pose,
                pose: c.cout_pose,
                benefice: c.benefice(p),
            })
        })
        .collect();

    // --- Feuille Devis ---
    let mut f = Feuille::new(
        "Devis",
        &[5.0, 3.2, 3.8, 4.6, 2.2, 2.2, 2.2, 2.2, 2.8, 2.8, 2.8, 2.8, 2.8, 2.8],
    );
    f.ligne(vec![Cell::Texte(format!("Devis : {}", projet.nom), "ce_titre")]);
    f.ligne(vec![gras("Projet"), texte(&projet.nom)]);
    f.ligne(vec![gras("Client"), texte(&projet.client)]);
    f.ligne(vec![gras("Adresse"), texte(&projet.adresse)]);
    f.ligne(vec![gras("Date"), texte(date_texte(date))]);
    f.ligne(vec![]);
    let titres = [
        "Sous-ensemble",
        "Type",
        "Essence",
        "Vantaux",
        "Largeur (mm)",
        "Hauteur (mm)",
        "Épaisseur (mm)",
        "Flèche du cintre (mm)",
        "Prix d'achat HT",
        "Main-d'œuvre fabrication HT",
        "Prix de vente volet HT (hors pose)",
        "Pose HT",
        "Total vente HT (volet + pose)",
        "Bénéfice HT",
    ];
    let r_entete = f.entete(&titres);
    // colonnes des montants
    let (c_achat, c_mo, c_vente, c_pose, c_total, c_benef) = (8, 9, 10, 11, 12, 13);
    for (se, l) in projet.sous_ensembles.iter().zip(&lignes) {
        let r = f.lignes.len() + 1;
        let mut cells = vec![
            texte(&se.nom),
            texte(se.type_volet.label()),
            texte(se.essence.label()),
            texte(se.vantaux.label()),
            Cell::Nombre(se.largeur_mm, 0),
            Cell::Nombre(se.hauteur_mm, 0),
            Cell::Nombre(se.epaisseur_mm, 0),
            Cell::Nombre(se.cintre_effectif(), 0),
        ];
        match l {
            Some(l) => cells.extend([
                Cell::Euros(l.achats, ""),
                Cell::Euros(l.main_oeuvre, ""),
                Cell::Euros(l.vente_volet, ""),
                Cell::Euros(l.pose, ""),
                Cell::Formule(
                    format!("[.{}{r}]+[.{}{r}]", col(c_vente), col(c_pose)),
                    l.vente_volet + l.pose,
                    "",
                ),
                Cell::Euros(l.benefice, ""),
            ]),
            None => cells.push(texte("calcul indisponible")),
        }
        f.ligne(cells);
    }
    let (r0, r1) = (r_entete + 1, f.lignes.len());
    let somme = |c: usize, v: f32| somme_col(c, v, r0, r1);
    let tot = |g: fn(&Ligne) -> f32| lignes.iter().flatten().map(g).sum::<f32>();
    let mut total = vec![gras("Total HT")];
    total.extend(std::iter::repeat_n(Cell::Vide, c_achat - 1));
    total.extend([
        somme(c_achat, tot(|l| l.achats)),
        somme(c_mo, tot(|l| l.main_oeuvre)),
        somme(c_vente, tot(|l| l.vente_volet)),
        somme(c_pose, tot(|l| l.pose)),
        somme(c_total, tot(|l| l.vente_volet + l.pose)),
        somme(c_benef, tot(|l| l.benefice)),
    ]);
    f.ligne(total);
    f.ligne(vec![]);
    f.ligne(vec![texte(format!(
        "Montants hors taxes (HT). Prix de vente volet = main-d'œuvre de fabrication ({} €/h HT) + fournitures avec une marge de {} % du prix de vente. La pose est comptée à part.",
        nombre(p.taux_horaire, 2),
        nombre(p.marge_fournitures_pct, 0)
    ))]);

    // --- Feuille Détail ---
    let mut d = Feuille::new("Détail", &[5.0, 2.6, 2.8, 2.6, 2.6, 2.8, 2.6, 2.6, 2.8, 2.6, 2.6]);
    d.ligne(vec![Cell::Texte(format!("Détail : {}", projet.nom), "ce_titre")]);
    d.ligne(vec![]);
    let r_entete = d.entete(&[
        "Sous-ensemble",
        "Bois HT",
        "Quincaillerie HT",
        "Finition HT",
        "Prix d'achat HT",
        "Prix de vente fourniture HT",
        "Heures fabrication",
        "Main-d'œuvre fabrication HT",
        "Heures pose",
        "Pose HT",
        "Bénéfice HT",
    ]);
    for (se, l) in projet.sous_ensembles.iter().zip(&lignes) {
        let r = d.lignes.len() + 1;
        let mut cells = vec![texte(&se.nom)];
        match l {
            Some(l) => cells.extend([
                Cell::Euros(l.bois, ""),
                Cell::Euros(l.quincaillerie, ""),
                Cell::Euros(l.finition, ""),
                Cell::Formule(format!("[.B{r}]+[.C{r}]+[.D{r}]"), l.achats, ""),
                Cell::Euros(l.vente_fourniture, ""),
                Cell::Nombre(l.heures, 2),
                Cell::Euros(l.main_oeuvre, ""),
                Cell::Nombre(l.heures_pose, 2),
                Cell::Euros(l.pose, ""),
                Cell::Euros(l.benefice, ""),
            ]),
            None => cells.push(texte("calcul indisponible")),
        }
        d.ligne(cells);
    }
    let (r0, r1) = (r_entete + 1, d.lignes.len());
    let mut total = vec![gras("Total HT")];
    for (c, v) in [
        (1, tot(|l| l.bois)),
        (2, tot(|l| l.quincaillerie)),
        (3, tot(|l| l.finition)),
        (4, tot(|l| l.achats)),
        (5, tot(|l| l.vente_fourniture)),
    ] {
        total.push(somme_col(c, v, r0, r1));
    }
    total.push(Cell::Nombre(tot(|l| l.heures), 2));
    total.push(somme_col(7, tot(|l| l.main_oeuvre), r0, r1));
    total.push(Cell::Nombre(tot(|l| l.heures_pose), 2));
    total.push(somme_col(9, tot(|l| l.pose), r0, r1));
    total.push(somme_col(10, tot(|l| l.benefice), r0, r1));
    d.ligne(total);

    let mut styles_col = Vec::new();
    let corps = f.rendre(&mut styles_col) + &d.rendre(&mut styles_col);
    let styles_colonnes: String = styles_col
        .iter()
        .map(|nom| {
            let cm = nom.trim_start_matches("co_").parse::<f32>().unwrap_or(250.0) / 100.0;
            format!(
                "<style:style style:name=\"{nom}\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"{cm}cm\"/></style:style>"
            )
        })
        .collect();
    let content = format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0" xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2" office:version="1.2">
<office:automatic-styles>
<number:currency-style style:name="N_EUR"><number:number number:decimal-places="2" number:min-decimal-places="2" number:min-integer-digits="1" number:grouping="true"/><number:text> </number:text><number:currency-symbol number:language="fr" number:country="FR">€</number:currency-symbol></number:currency-style>
<number:number-style style:name="N_0"><number:number number:decimal-places="0" number:min-integer-digits="1"/></number:number-style>
<number:number-style style:name="N_2"><number:number number:decimal-places="2" number:min-decimal-places="2" number:min-integer-digits="1"/></number:number-style>
<style:style style:name="ce_eur" style:family="table-cell" style:data-style-name="N_EUR"/>
<style:style style:name="ce_eur_gras" style:family="table-cell" style:data-style-name="N_EUR"><style:table-cell-properties fo:border-top="0.5pt solid #000000"/><style:text-properties fo:font-weight="bold"/></style:style>
<style:style style:name="ce_n0" style:family="table-cell" style:data-style-name="N_0"/>
<style:style style:name="ce_n2" style:family="table-cell" style:data-style-name="N_2"/>
<style:style style:name="ce_gras" style:family="table-cell"><style:text-properties fo:font-weight="bold"/></style:style>
<style:style style:name="ce_titre" style:family="table-cell"><style:text-properties fo:font-size="14pt" fo:font-weight="bold"/></style:style>
<style:style style:name="ce_entete" style:family="table-cell"><style:table-cell-properties fo:background-color="#dddddd" fo:wrap-option="wrap" style:vertical-align="middle" fo:border="0.5pt solid #000000"/><style:paragraph-properties fo:text-align="center"/><style:text-properties fo:font-weight="bold"/></style:style>
<style:style style:name="ro_entete" style:family="table-row"><style:table-row-properties style:row-height="1.2cm" style:use-optimal-row-height="false"/></style:style>
{styles_colonnes}
</office:automatic-styles>
<office:body><office:spreadsheet>{corps}</office:spreadsheet></office:body>
</office:document-content>
"##
    );
    let manifest = r#"<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2">
<manifest:file-entry manifest:full-path="/" manifest:version="1.2" manifest:media-type="application/vnd.oasis.opendocument.spreadsheet"/>
<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>
<manifest:file-entry manifest:full-path="meta.xml" manifest:media-type="text/xml"/>
</manifest:manifest>
"#;
    let (a, m, j) = date;
    let meta = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.2">
<office:meta><meta:generator>Volets</meta:generator><dc:title>Devis : {}</dc:title><meta:creation-date>{a:04}-{m:02}-{j:02}T00:00:00</meta:creation-date></office:meta>
</office:document-meta>
"#,
        xml(&projet.nom)
    );
    zip::archive(
        &[
            ("mimetype", b"application/vnd.oasis.opendocument.spreadsheet"),
            ("META-INF/manifest.xml", manifest.as_bytes()),
            ("meta.xml", meta.as_bytes()),
            ("content.xml", content.as_bytes()),
        ],
        date,
    )
}

fn somme_col(c: usize, v: f32, r0: usize, r1: usize) -> Cell {
    if r1 >= r0 {
        Cell::Formule(format!("SUM([.{0}{r0}:.{0}{r1}])", col(c)), v, "ce_eur_gras")
    } else {
        Cell::Euros(0.0, "ce_eur_gras")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SousEnsemble;

    #[test]
    fn devis_genere() {
        let mut p = Projet { client: "M. & Mme <Test>".into(), ..Default::default() };
        p.sous_ensembles.push(SousEnsemble::default());
        let z = devis(&p, &Preferences::default());
        assert_eq!(&z[0..2], b"PK");
        let txt = String::from_utf8_lossy(&z);
        assert!(txt.contains("M. &amp; Mme &lt;Test&gt;"));
        assert!(txt.contains("of:=SUM([.I8:.I8])"));
    }
}
