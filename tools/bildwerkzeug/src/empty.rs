//! A page that has nothing to show is no picture: without the data of the game the window draws a line that says so,
//! and that line must not end up on the website. The lines are those of the program, taken by their text keys, so they
//! are found in every language the run draws in.

use versekit_core::language::t;

/// Lines that say a page has no data or that reading it failed.
pub const NO_DATA: &[&str] = &[
    "kein_katalog",
    "s_ac_keine",
    "s_ac_keine_werte",
    "s_af_leer",
    "s_au_leer",
    "s_bank_keine_antraege",
    "s_bank_keine_konten",
    "s_bank_noch_nichts",
    "s_bd_keine_auftraege",
    "s_bd_nichts",
    "s_ek_kein_schiff",
    "s_ek_nichts_offen",
    "s_ek_ohne_daten",
    "s_er_kat_weg",
    "s_fi_leer",
    "s_fl_nichts_geplant",
    "s_flb_leer",
    "s_fv_kein_spielwert",
    "s_fv_w_keine_datei",
    "s_gh_kein_geraet",
    "s_gr_keine_datei",
    "s_gr_rechner_leer",
    "s_hd_keine_bergbau",
    "s_hd_ld_ohne_daten",
    "s_hd_ld_ohne_katalog",
    "s_hd_ohne_daten",
    "s_he_keine_daten",
    "s_he_nichts",
    "s_hg_leer",
    "s_hg_ohne_daten",
    "s_hgl_ohne_daten",
    "s_js_datei_gesperrt",
    "s_js_keine_datei",
    "s_js_leer",
    "s_mu_merkliste_leer",
    "s_mu_nicht_erreichbar",
    "s_ol_keine_orga",
    "s_p9_keine_rezepte",
    "s_p9_werte_fehlen",
    "s_pf_ohne_daten",
    "s_pg_leer",
    "s_sl_keine_einheit",
    "s_sl_keine_lagerrechte",
    "s_sl_leer",
    "s_st_kein_netz",
    "s_st_leer",
    "s_sx_leer",
    "s_tk_ohne_spieldaten",
    "s_tq_kein_spiel",
    "s_vk_kein_stand",
    "s_wik_bedarf_leer",
    "s_wik_leer",
    "s_wik_neu_leer",
    "s_wl_leer",
    "s_wr_netz",
];

/// Lines shown while something is still read: the picture waits for them to go.
pub const LOADING: &[&str] = &[
    "kat_baut",
    "s_gh_liest",
    "s_gr_rechner_liest",
    "s_hd_ld_katalog",
    "s_ld_katalog_stand",
    "s_mu_laedt_daten",
    "s_p9_werte_lesen",
    "s_tk_laedt",
    "s_wr_hole",
];

/// Pictures that are meant to show one of the lines of [`NO_DATA`]: the name of the picture and the key.
pub const MEANT: &[(&str, &str)] = &[
    // The hangar of the made-up installation has ships, the list of ships to buy is the player's own and stays empty.
    ("hangar", "s_wl_leer"),
    ("hangarwerte", "s_wl_leer"),
];

/// Lines a page shows before anything was picked. The pictures named here show a pick: the name of the picture and
/// the key.
pub const UNTOUCHED: &[(&str, &str)] = &[("bergung", "s_zb_vorab_kopf"), ("zerlegen", "s_zb_vorab_kopf")];

/// Whether `shown` is the line `template`, whose places `{…}` may hold anything.
pub fn reads(template: &str, shown: &str) -> bool {
    let mut parts = Vec::new();
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        parts.push(before);
        rest = after.split_once('}').map_or("", |(_, after)| after);
    }
    if parts.is_empty() {
        return template == shown;
    }
    let Some(mut left) = shown.strip_prefix(parts[0]) else {
        return false;
    };
    for part in &parts[1..] {
        let Some(at) = left.find(part) else {
            return false;
        };
        left = &left[at + part.len()..];
    }
    if rest.is_empty() { true } else { left.ends_with(rest) }
}

/// The first of `shown` that is one of the lines `keys` in the language of the run, with its key. Lines the picture
/// `name` is meant to show are passed over.
pub fn found(name: &str, keys: &[&'static str], shown: &[String]) -> Option<(&'static str, String)> {
    keys.iter().filter(|key| !MEANT.contains(&(name, **key))).find_map(|key| {
        let template = t(key);
        shown.iter().find(|line| reads(&template, line)).map(|line| (*key, line.clone()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use versekit_core::language::{Lang, t_in};

    #[test]
    fn every_key_is_a_text_of_the_program_in_both_languages() {
        for key in NO_DATA.iter().chain(LOADING).chain(UNTOUCHED.iter().map(|(_, key)| key)) {
            for lang in [Lang::De, Lang::En] {
                let text = t_in(lang, key);
                assert!(!text.is_empty() && text != *key, "{key} has no text");
                let fixed = text.split(['{', '}']).step_by(2).map(str::len).sum::<usize>();
                assert!(fixed >= 8, "{key}: too little fixed text, the line would match too much");
            }
        }
        for (name, key) in MEANT {
            assert!(NO_DATA.contains(key), "{name}: {key} is not one of the lines");
        }
    }

    #[test]
    fn a_line_with_places_is_read_with_any_content() {
        assert!(reads("Keine Spielwerte.", "Keine Spielwerte."));
        assert!(!reads("Keine Spielwerte.", "Keine Spielwerte. Neu"));
        assert!(reads("{n} Schiffe fehlen: {s}", "3 Schiffe fehlen: Meteor"));
        assert!(reads("Lager nicht geholt: {0}", "Lager nicht geholt: Zeit"));
        assert!(reads("vor {0} Tagen", "vor 3 Tagen"));
        assert!(!reads("vor {0} Tagen", "vor 3 Stunden"));
        assert!(!reads("Stand {0}.", "Der Stand 1."));
    }
}
