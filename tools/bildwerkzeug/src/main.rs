// VerseKit — companion for Star Citizen.
// Copyright (C) 2026 Xharig
//
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! Renders the window model of the sample page without a window
//! (egui_kittest on wgpu), clicks and drags in it and saves PNGs, for README
//! and forum images.
//!
//! Usage, from this folder:
//!     cargo run --release -- <target folder> [scheme] [what] [search word] [--en]
//! `scheme`: original, eis, blau, nebel, glut, kontrast, krt (default krt).
//! `what`: alle (default), uebersicht, kachel, gruppen, filter, assistent,
//! seite (opens the first menu filter hit for the search word),
//! einrichtung (every step of the real setup assistant for a new program),
//! willkommen (every step of the short setup "Willkommen in 5.0" for a program
//! set up with 4.12; both on a throwaway data folder, nothing of the computer
//! is touched), galerie (the pictures of the gallery of 5.0, 700 × 430),
//! webseite (one picture of the whole window per page of the website, 1400 × 860; a fourth word names a
//! single picture, e.g. `beziehungen`), overlay (the overlay window on made-up finds, for the website and
//! the README, and the same window twice with the notice of an armistice zone), kartellbank (the page of the Cartel
//! Bank on the made-up bank of the sample page), updatewartet (a check picture of an update that has waited three days, in the overlay and the
//! bar of the main window, with the game closed and running), kompass (a check picture of the overlay on the
//! tab "Dashboard" with the compass band above the tabs and the rings of supplies and ranges), uebersichtsreiter
//! (check pictures of the two tabs of the overview, cards and hidden, three cards hidden), gutgruen (a check picture
//! of the tiles of the overview at a good, a yellow, an orange and a red level in four schemes), echt (the pages that read the game folder and the
//! data folder, on a made-up installation in a throwaway folder, the hangar with the slots of the game data among
//! them and `hangarwerte` with the hover of the base values of a ship; `--markt=<folder>` gives the price
//! lists and the slot files to copy; a fourth word names a single picture), verbunden (the pages that need a connection to the
//! Basetool, on the demonstration Basetool of the program), farbschemata (the page "Darstellung" in each colour
//! scheme), notiz-markdown (the notes page with one note pasted as Markdown), koerper (the overview with the
//! body healthy, slightly and badly hurt).
//! `--en` draws in English (default German).
//! Targets are found by their names and roles, not by fixed points, so the
//! images keep working when the sample page changes.
use egui::accesskit::Role;
use egui::{Pos2, Rect, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use versekit_ui::sample::SamplePage;

mod empty;
mod install;

/// Hover text of a group head in the sidebar.
const GROUP_HEAD: &str = "Klicken: auf- und zuklappen · Ziehen: verschieben";
/// Heading of the wizard card on the full sample page.
const WIZARD: &str = "Einrichtungsassistent (Schritte links anklickbar)";
/// Size of the window model in points.
const WINDOW: egui::Vec2 = vec2(1226.0, 548.0);
/// Rendered pixels per point.
const SCALE: f32 = 2.0;

struct Shots {
    dir: String,
    harness: Harness<'static>,
}

impl Shots {
    fn steps(&mut self, n: usize) {
        self.harness.run_steps(n);
    }
    fn hover(&mut self, pos: Pos2) {
        self.harness.hover_at(pos);
        self.steps(2);
    }
    fn click(&mut self, pos: Pos2) {
        self.hover(pos);
        self.harness.drag_at(pos);
        self.steps(1);
        self.harness.drop_at(pos);
        self.steps(3);
    }
    /// Presses at `from` and moves to `to` in small steps, keeps the button down.
    fn hold_and_move(&mut self, from: Pos2, to: Pos2) {
        self.hover(from);
        self.harness.drag_at(from);
        self.steps(1);
        for i in 1..=12 {
            let p = from + (to - from) * (i as f32 / 12.0);
            self.harness.hover_at(p);
            self.steps(1);
        }
        self.steps(2);
    }
    fn release(&mut self, at: Pos2) {
        self.harness.drop_at(at);
        self.steps(4);
    }
    fn type_text(&mut self, text: &str) {
        self.harness.event(egui::Event::Text(text.to_string()));
        self.steps(3);
    }
    /// Places of the elements named `label` (hover texts and buttons), top to bottom.
    fn named(&self, label: &str) -> Vec<Rect> {
        sorted(self.harness.query_all_by_label(label).map(|n| n.rect()).collect())
    }
    /// Places of the texts that read `text`, top to bottom.
    fn texts(&self, text: &str) -> Vec<Rect> {
        sorted(self.harness.query_all_by_value(text).map(|n| n.rect()).collect())
    }
    /// The first element named `label`, or else the first text that reads it;
    /// ends the run when there is neither.
    fn first_named(&self, label: &str) -> Rect {
        let found = self.named(label).into_iter().chain(self.texts(label)).next();
        found.unwrap_or_else(|| panic!("„{label}“ nicht gefunden"))
    }
    /// The first text that reads `text`; ends the run when there is none.
    fn first_text(&self, text: &str) -> Rect {
        *self.texts(text).first().unwrap_or_else(|| panic!("Text „{text}“ nicht gefunden"))
    }
    /// The menu filter: the first text field of the window model.
    fn filter_field(&self) -> Rect {
        let fields = sorted(self.harness.query_all_by_role(Role::TextInput).map(|n| n.rect()).collect());
        *fields.first().expect("Menüfilter nicht gefunden")
    }
    /// Types `word` into the menu filter.
    fn filter(&mut self, word: &str) {
        let field = self.filter_field();
        self.click(field.center());
        self.type_text(word);
    }
    fn snap(&mut self, name: &str, area: Option<Rect>) {
        self.harness.remove_cursor();
        self.steps(3);
        // The graphics card may be slow to answer on a computer under load: a few tries before giving up.
        let image = (0..5)
            .find_map(|_| {
                self.harness.render().ok().or_else(|| {
                    std::thread::sleep(std::time::Duration::from_millis(800));
                    None
                })
            })
            .expect("render");
        let image = match area {
            Some(area) => image::imageops::crop_imm(
                &image,
                (area.min.x * SCALE) as u32,
                (area.min.y * SCALE) as u32,
                (area.width() * SCALE) as u32,
                (area.height() * SCALE) as u32,
            )
            .to_image(),
            None => image,
        };
        image.save(format!("{}/{name}.png", self.dir)).expect("Bild speichern");
        println!("gespeichert: {name}");
    }
    /// The texts of the page: what the elements read and how they are named.
    fn shown(&self) -> Vec<String> {
        use egui_kittest::kittest::NodeT;
        self.harness
            .query_all_by(|n| n.label().is_some() || n.value().is_some())
            .flat_map(|n| [n.accesskit_node().label(), n.accesskit_node().value()])
            .flatten()
            .collect()
    }
    /// Waits for what the page `name` still reads in the background ([`empty::LOADING`]); ends the run after two
    /// minutes.
    fn wait_for_reading(&mut self, name: &str) {
        let mut waited = 0;
        while let Some((key, line)) = empty::found(name, empty::LOADING, &self.shown()) {
            assert!(waited < 240, "{name}: still reading after two minutes (\"{line}\", {key}), no picture");
            std::thread::sleep(std::time::Duration::from_millis(500));
            self.steps(3);
            waited += 1;
        }
        if waited > 0 {
            self.steps(6);
        }
    }
    /// Ends the run when the page `name` says that it has no data ([`empty::NO_DATA`]). Called before a picture is
    /// saved, so a picture that is already there stays as it is.
    fn require_data(&mut self, name: &str) {
        self.wait_for_reading(name);
        let shown = self.shown();
        let before = empty::UNTOUCHED.iter().filter(|(picture, _)| *picture == name);
        for (_, key) in before {
            assert!(
                empty::found(name, &[*key], &shown).is_none(),
                "{name}: nothing is opened, the page shows what it shows before a pick ({key}), no picture saved."
            );
        }
        if let Some((key, line)) = empty::found(name, empty::NO_DATA, &shown) {
            panic!(
                "{name}: the page says \"{line}\" ({key}), no picture saved. The data of the game is missing: draw it \
                 with `echt` and `--markt=<folder>` (and `--p4k=<Data.p4k>` for the maps)."
            );
        }
    }
}

fn sorted(mut rects: Vec<Rect>) -> Vec<Rect> {
    rects.sort_by(|a, b| a.min.y.total_cmp(&b.min.y).then(a.min.x.total_cmp(&b.min.x)));
    rects
}

/// Runs the page in a harness of `size`; fonts arrive one frame after
/// install, like in eframe's setup.
fn harness(mut page: SamplePage, size: egui::Vec2) -> Harness<'static> {
    let mut installed = false;
    Harness::builder()
        .with_size(size)
        .with_pixels_per_point(SCALE)
        .with_max_steps(50)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui(move |ui| {
            if !installed {
                versekit_ui::install(ui.ctx());
                installed = true;
                ui.ctx().request_repaint();
                return;
            }
            page.show(ui);
        })
}

/// The settings file of a program set up with 4.12 (made anonymous): the short setup needs a program that was set
/// up before 5.0.
const SETTINGS_OF_4_12: &str = include_str!("../../pruefdaten/einstellungen-4-12-beispiel.json");

/// A throwaway data folder with a game folder (an old `Game.log` in `LIVE`: the game does not run, so the short
/// setup may open), the settings of a program set up with 4.12 where `set_up` says so. Nothing of the computer
/// is touched, and the Basetool cannot go out.
fn throwaway(set_up: bool) -> (install::Scratch, versekit_core::paths::Paths) {
    use versekit_core::envvars::{ENV_HOME, ENV_NO_NET};
    use versekit_core::paths::{ENV_INSTALL_DIR, Host, Paths};
    // The picture shows the game folder in the field: a path in the home folder would show the name of the
    // user. The folder lies under `tmp` in the root of the drive the tool runs from instead, and falls back to
    // the temporary folder where that is not allowed. It goes when the guard is dropped.
    let dir = install::Scratch::new();
    let live = dir.join("StarCitizen").join("LIVE");
    std::fs::create_dir_all(&live).expect("Ordner");
    let data = dir.join("Daten");
    std::fs::create_dir_all(&data).expect("Datenordner");
    let log = live.join("Game.log");
    std::fs::write(&log, "").expect("Log");
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
    std::fs::File::options().write(true).open(&log).expect("Log").set_modified(old).expect("Zeit");
    if set_up {
        std::fs::write(data.join("einstellungen.json"), SETTINGS_OF_4_12).expect("Einstellungen");
    }
    let (home, data, game) =
        (dir.to_string_lossy().into_owned(), data.to_string_lossy().into_owned(), live.to_string_lossy().into_owned());
    let host = Host::new(
        versekit_core::pypath::Flavor::native(),
        &[(ENV_HOME, &data), ("HOME", &home), ("USERPROFILE", &home), (ENV_NO_NET, "1"), (ENV_INSTALL_DIR, &game)],
        &home,
    );
    (dir, Paths::new(host))
}

/// Saves a picture of every step of the setup assistant: the full one (`short` false, a new program) or the
/// short one `Willkommen in 5.0` (a program set up with 4.12). The assistant is the real one on a throwaway
/// folder; each step is confirmed as a player does, and the game step waits for the reading of the logs.
/// `tag` names the pictures: `<tag>_<language>_<scheme>_<step>.png`.
fn assistant_steps(dir: String, scheme: &str, short: bool, english: bool) {
    let (tmp, paths) = throwaway(short);
    let mut page = SamplePage::with_settings(paths);
    let opened = if short { page.open_short_if_needed() } else { page.open_setup_if_needed() };
    assert!(opened, "der Assistent hat sich nicht geöffnet");
    let mut s = Shots { dir, harness: harness(page, vec2(1100.0, 780.0)) };
    s.steps(30);
    let tag = if short { "willkommen" } else { "einrichtung" };
    let lang = if english { "en" } else { "de" };
    // How many steps there are: the counter of the first one says it.
    let counter = |k: usize, n: usize| {
        versekit_core::language::tf(
            "schritt_von",
            &[("0", versekit_core::language::Arg::from(k)), ("1", versekit_core::language::Arg::from(n))],
        )
    };
    let total = (1..=14).find(|n| !s.texts(&counter(1, *n)).is_empty()).expect("Schrittzähler nicht gefunden");
    let confirm = versekit_core::language::t("s_mlg_bestaetigen");
    for k in 1..=total {
        s.snap(&format!("{tag}_{lang}_{scheme}_{k:02}"), None);
        if k == total {
            break;
        }
        // Confirm; the game step keeps the player until the logs are read, so it is asked again.
        let mut shown_wait = false;
        for _ in 0..200 {
            if let Some(button) = s.named(&confirm).first().copied() {
                s.click(button.center());
            }
            s.steps(3);
            if !s.texts(&counter(k + 1, total)).is_empty() {
                break;
            }
            if !shown_wait {
                // The step stayed: the reading. Wait a moment and show what it says.
                shown_wait = true;
                std::thread::sleep(std::time::Duration::from_millis(1500));
                s.steps(6);
                s.snap(&format!("{tag}_{lang}_{scheme}_{k:02}b"), None);
            } else {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        s.steps(30);
    }
    drop(tmp);
}

/// The pictures of the gallery "Was ist neu in 5.0": the page of each highlight on the sample data in a tall window
/// drawn at twice the size; a part of the page in the proportions of the gallery, from the text of its place where
/// it has one, is cut out and shrunk to 700 × 430 pixels. Named as the gallery takes them: `<picture>.png`, in
/// English `<picture>-en.png`.
fn gallery_pictures(dir: &str, english: bool) {
    use versekit_core::gallery::{Target, highlights};
    use versekit_core::language::t;
    // Tall enough that the place of each highlight stands in the window without scrolling: the picture is cut
    // out around it.
    const SIZE: egui::Vec2 = vec2(1400.0, 2400.0);
    // Where the page begins below the head bar and the update bar of the sample page, in points.
    const PAGE_TOP: f32 = 92.0;
    // The group of each page in the menu, and the text the picture scrolls to.
    let places: [(&str, &str, Option<&str>); 5] = [
        ("hf_einkaufsliste", "hf_gruppe_npcs", None),
        ("hf_meinlager", "hf_gruppe_flotte", None),
        ("hf_liste", "hf_gruppe_industrie", None),
        ("hf_allgemein", "hf_gruppe_einst", Some("s_ei_datenschutz")),
        ("hf_overlay", "hf_gruppe_einst", Some("s_ov_gruppe_wann")),
    ];
    for point in highlights("5.0.0") {
        let Target::Page(key) = point.target else { continue };
        let (_, group, anchor) = places.iter().find(|(k, _, _)| *k == key).copied().expect("Ort im Menü");
        let mut page = SamplePage::preview();
        let (mut installed, mut opened) = (false, false);
        let harness = Harness::builder()
            .with_size(SIZE)
            .with_pixels_per_point(SCALE)
            .with_max_steps(50)
            .with_accessibility_check(false)
            .wgpu()
            .build_ui(move |ui| {
                if !installed {
                    versekit_ui::install(ui.ctx());
                    installed = true;
                    ui.ctx().request_repaint();
                    return;
                }
                if !opened {
                    page.open_page(ui.ctx(), key, group);
                    opened = true;
                }
                page.show(ui);
            });
        let mut s = Shots { dir: dir.to_string(), harness };
        s.steps(12);
        // The events of the overlay stand in the tab "Sichtbarkeit & Verhalten" of its page.
        if anchor == Some("s_ov_gruppe_wann") {
            let tab = s.first_named(&t("s_reiter_ov_sichtbar"));
            s.click(tab.center());
            s.steps(12);
        }
        // The place of the text the picture shows first; none: the head of the page.
        let shown_from = anchor.map(|anchor| {
            // A group title is drawn in capitals: the text is compared without case.
            let text = t(anchor).to_lowercase();
            // A long page holds the text below the window: the page scrolls until the text stands in view.
            s.hover(pos2(800.0, 1200.0));
            let mut found = None;
            for _ in 0..40 {
                let text = text.clone();
                found = s
                    .harness
                    .query_all_by(move |node| {
                        node.label()
                            .or_else(|| node.value())
                            .is_some_and(|shown| shown.to_lowercase().starts_with(&text))
                    })
                    .map(|node| node.rect().min.y)
                    .next();
                if found.is_some() {
                    break;
                }
                s.harness.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, -400.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                });
                s.steps(6);
            }
            found.unwrap_or_else(|| panic!("„{}“ nicht gefunden", t(anchor)))
        });
        s.require_data(point.picture);
        s.harness.remove_cursor();
        s.steps(3);
        let image = (0..5)
            .find_map(|_| {
                s.harness.render().ok().or_else(|| {
                    std::thread::sleep(std::time::Duration::from_millis(800));
                    None
                })
            })
            .expect("render");
        // The page alone: right of the menu (its filter field and the button beside it mark the edge), below the
        // head bar and the bar of the made-up update of the sample page, in the proportions of the gallery.
        let left = s.filter_field().max.x + 30.0;
        // The general page is short: its picture is cut from the top of the page and closer, so it is filled and the
        // group of the privacy switches stands in it.
        let close = anchor == Some("s_ei_datenschutz");
        let width = if close { 960.0 } else { SIZE.x - left };
        let height = width * 430.0 / 700.0;
        let top =
            if close { PAGE_TOP } else { shown_from.map_or(PAGE_TOP, |y| y - 40.0).clamp(PAGE_TOP, SIZE.y - height) };
        let page = image::imageops::crop_imm(
            &image,
            (left * SCALE) as u32,
            (top * SCALE) as u32,
            (width * SCALE) as u32,
            (height * SCALE) as u32,
        )
        .to_image();
        let small = image::imageops::resize(&page, 700, 430, image::imageops::FilterType::Lanczos3);
        let name = format!("{}/{}{}.png", s.dir, point.picture, if english { "-en" } else { "" });
        small.save(&name).expect("Bild speichern");
        println!("gespeichert: {name}");
    }
}

/// The pages of the website that are only there with a standing connection to the Basetool.
const CONNECTED_PAGES: [&str; 2] = ["bedarf", "staffellager"];

/// The pictures of the website: the whole window model with the menu, one page each on the sample data, drawn at
/// twice the size and shrunk to 1400 × 860 pixels. Named as the website takes them: `screenshot-<name>.png`, in
/// English `screenshot-<name>-en.png`. A page key of `None` is the start page the window opens on.
fn website_pictures(dir: &str, english: bool, only: Option<&str>) {
    // The pictures of the start page and of every stop of the tour (`assets/seite.js`). The hangar is drawn by
    // `echt`: its slots come from the game data of the made-up installation.
    let pages: [(&str, Option<&str>); 58] = [
        ("auftragsfinder", Some("s_af_seite")),
        // The pages of an org's data, on the made-up org of the preview.
        ("orga-lager", Some("s_ol_seite")),
        ("orga-auftraege", Some("s_oa_seite")),
        ("uebersicht", None),
        ("notizen", Some("hf_notizen")),
        ("liste", Some("hf_liste")),
        // The tab "Scans" of the same page, on the made-up scans of the sample page.
        ("liste-scans", Some("hf_liste")),
        ("fortschritt", Some("hf_fortschritt")),
        ("auftragslog", Some("hf_auftragslog")),
        // The offers of the trader Wikelo against the made-up stock of the sample page.
        ("wikelo", Some("hf_wikelo")),
        ("meinlager", Some("hf_meinlager")),
        ("staffellager", Some("hf_staffellager")),
        ("herstellung", Some("hf_herstellung")),
        ("farmliste", Some("hf_farmliste")),
        ("bergbau", Some("hf_bergbau")),
        ("raffinerien", Some("hf_raffinerien")),
        ("bergung", Some("hf_bergung")),
        ("laeden", Some("hf_laeden")),
        ("verkauf", Some("hf_verkauf")),
        // The picture of the questions page: the trade page with a good and its amount.
        ("faq-verkauf", Some("hf_verkauf")),
        ("routen", Some("hf_routen")),
        ("finanzen", Some("hf_finanzen")),
        ("kartellbank", Some("hf_bank")),
        ("bedarf", Some("hf_bedarf")),
        ("einkaufsliste", Some("hf_einkaufsliste")),
        ("contested", Some("hf_contested")),
        ("statistik", Some("hf_st_uebersicht")),
        ("statistik-schiffe", Some("hf_st_schiffe")),
        ("statistik-auftraege", Some("hf_st_auftraege")),
        ("statistik-quantum", Some("hf_st_quantum")),
        ("statistik-stabil", Some("hf_st_stabil")),
        ("statistik-flugbuch", Some("hf_st_flugbuch")),
        ("allgemein", Some("hf_allgemein")),
        ("toene", Some("hf_toene")),
        ("anzeige", Some("hf_overlay")),
        ("streamdeck", Some("hf_streamdeck")),
        // The tab of the Touch Portal plugin on the same page.
        ("touchportal", Some("hf_streamdeck")),
        ("darstellung", Some("hf_darstellung")),
        ("ordner", Some("hf_ordner")),
        ("module", Some("hf_module")),
        ("startprogramme", Some("hf_startprogramme")),
        ("orga-verbinden", Some("s_os_seite")),
        // The tab "Dienste": the switch for scmdb.net, which the questions page points at.
        ("dienste", Some("s_dienste")),
        ("bestand", Some("hf_sichern")),
        ("auftragstexte", Some("hf_spiel")),
        ("uebersetzung", Some("hf_uebersetzung")),
        ("grafik", Some("hf_grafik")),
        ("blickwinkel", Some("hf_blickwinkel")),
        ("joysticks", Some("hf_joysticks")),
        ("achsen", Some("hf_achsen")),
        // Pages that left the menu: the window opens the page that took over, at the place of the old one (the
        // card of the shader cache on the page Grafik, the tab "Beziehungen" of the handle search).
        ("shader", Some("hf_shader")),
        ("ueber", Some("hf_ueber")),
        ("handlesuche", Some("hf_handlesuche")),
        ("beziehungen", Some("hf_beziehungen")),
        // The picture of the README: the stock filtered to what lies there to sell.
        ("meinlager-verkauf", Some("hf_meinlager")),
        ("patchaenderungen", Some("hf_patchaenderungen")),
        ("serverstatus", Some("hf_serverstatus")),
        ("danke", Some("hf_danke")),
    ];
    for (name, key) in pages {
        if only.is_some_and(|only| only != name) {
            continue;
        }
        // A run over all pages leaves those that read the game folder to `echt` and those that need the Basetool
        // to `verbunden`.
        if only.is_none() && (REAL_PAGES.iter().any(|(real, _)| *real == name) || CONNECTED_PAGES.contains(&name)) {
            continue;
        }
        // The Cartel Bank page is only in the menu of a window with its switch on and a connection standing: the
        // picture takes the page on its made-up bank.
        let page = match name {
            "kartellbank" => SamplePage::preview_still_bank(),
            // The plugin connected and keys missing, as the tour tells of the page.
            "streamdeck" | "touchportal" => SamplePage::preview_still_streamdeck(),
            "faq-verkauf" => SamplePage::preview_still_sale(),
            "patchaenderungen" => SamplePage::preview_still_patches(),
            "auftragsfinder" => SamplePage::preview_still_finder(),
            _ => SamplePage::preview_still(),
        };
        // The picture of the questions page stands in the scheme "Original", whatever scheme the run draws in.
        let before = (name == "faq-verkauf").then(|| versekit_core::theme::current().id);
        if before.is_some() {
            versekit_core::theme::set_current("original");
        }
        page_picture(dir, english, name, key, page);
        if let Some(scheme) = before {
            versekit_core::theme::set_current(scheme);
        }
    }
}

/// The pictures of the telemetry on the overview, in the window model with the game running: `telemetrie-uebersicht`
/// (whole window, preset "Generell"), `telemetrie-anpassen` (tab "Anpassen"), `telemetrie-flug` (preset with the
/// board of lamps) and `telemetrie-start`, the section "Spieltelemetrie" cut out of the first. Saved as
/// `<name>.png` (`-en` in English), 1400 × 860 pixels except the cut.
fn telemetry_pictures(dir: &str, english: bool) {
    const SIZE: egui::Vec2 = vec2(1400.0, 860.0);
    for (name, customize, preset) in
        [("telemetrie-uebersicht", false, 0), ("telemetrie-anpassen", true, 0), ("telemetrie-flug", false, 1)]
    {
        let mut page = SamplePage::preview_still();
        page.use_own_frame(true);
        page.show_overview(customize, true, preset);
        let mut installed = false;
        let harness = Harness::builder()
            .with_size(SIZE)
            .with_pixels_per_point(SCALE)
            .with_max_steps(50)
            .with_accessibility_check(false)
            .wgpu()
            .build_ui(move |ui| {
                if !installed {
                    versekit_ui::install(ui.ctx());
                    installed = true;
                    ui.ctx().request_repaint();
                    return;
                }
                page.show(ui);
            });
        let mut s = Shots { dir: dir.to_string(), harness };
        s.steps(12);
        s.require_data(name);
        s.harness.remove_cursor();
        s.steps(3);
        let image = (0..5)
            .find_map(|_| {
                s.harness.render().ok().or_else(|| {
                    std::thread::sleep(std::time::Duration::from_millis(800));
                    None
                })
            })
            .expect("render");
        let small = image::imageops::resize(&image, 1400, 860, image::imageops::FilterType::Lanczos3);
        let end = if english { "-en" } else { "" };
        let file = format!("{}/{name}{end}.png", s.dir);
        small.save(&file).expect("Bild speichern");
        println!("gespeichert: {file}");
        if name == "telemetrie-uebersicht" {
            // The section of the start page: from the heading "Spieltelemetrie" to the hint line below the cards.
            let cut = image::imageops::crop_imm(&small, 240, 170, 1140, 488).to_image();
            let file = format!("{}/telemetrie-start{end}.png", s.dir);
            cut.save(&file).expect("Bild speichern");
            println!("gespeichert: {file}");
        }
    }
}

/// The overview in the window model with the game running, the body of the biometrics card healthy, slightly and
/// badly hurt: `koerper-gesund`, `koerper-leicht` and `koerper-schwer` (`-en` in English), 1400 × 860 pixels, so that
/// the three can be blended into each other.
fn body_pictures(dir: &str, english: bool) {
    use versekit_ui::biometrics_card::SampleBody;
    const SIZE: egui::Vec2 = vec2(1400.0, 860.0);
    let end = if english { "-en" } else { "" };
    for (name, state) in
        [("gesund", SampleBody::Healthy), ("leicht", SampleBody::Slight), ("schwer", SampleBody::Severe)]
    {
        let mut page = SamplePage::preview_still();
        page.use_own_frame(true);
        page.show_overview(false, true, 0);
        page.set_sample_body(state);
        let mut s = Shots { dir: dir.to_string(), harness: harness(page, SIZE) };
        s.steps(12);
        s.require_data(name);
        s.harness.remove_cursor();
        s.steps(3);
        let image = (0..5)
            .find_map(|_| {
                s.harness.render().ok().or_else(|| {
                    std::thread::sleep(std::time::Duration::from_millis(800));
                    None
                })
            })
            .expect("render");
        let small = image::imageops::resize(&image, 1400, 860, image::imageops::FilterType::Lanczos3);
        let file = format!("{}/koerper-{name}{end}.png", s.dir);
        small.save(&file).expect("Bild speichern");
        println!("gespeichert: {file}");
    }
}

/// Scrolls the column of the recipe on the crafting page down by the points `VERSEKIT_FABRICATOR_SCROLL` names, so
/// that the quality slider below the recipe stands in the picture.
fn scroll_recipe(s: &mut Shots) {
    let Some(down) = std::env::var("VERSEKIT_FABRICATOR_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) else {
        return;
    };
    s.hover(pos2(800.0, 650.0));
    s.harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -down),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    s.steps(12);
}

/// What a page gets done before its picture, so that it shows what it is for: a search typed into its field.
fn touch(name: &str, english: bool, s: &mut Shots) {
    // The action names of the game and the catalog are read beside the window: the picture waits until the lines
    // that tell of it are gone.
    if matches!(name, "tastaturkarte" | "joystickkarte" | "belegung" | "konten") {
        let words = if english {
            ["Reading the names", "Blueprint catalogue: step"]
        } else {
            ["Liest die Namen", "Bauplan-Katalog: Schritt"]
        };
        for _ in 0..240 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            s.steps(3);
            if !words.iter().any(|word| s.harness.query_all_by_label_contains(word).next().is_some()) {
                break;
            }
        }
        s.steps(6);
        // The second account chosen: its three blueprints are ticked.
        if name == "konten" {
            let tab = s.harness.query_all_by_label_contains(install::second_player()).next().map(|n| n.rect());
            let tab = tab.expect("Umschalter des zweiten Accounts");
            s.click(tab.center());
            s.steps(12);
        }
        return;
    }
    if name == "liste-scans" {
        // The tab names how many questions are open: "Scans (2)".
        let tab = s.harness.query_all_by_label_contains("Scans (").next().map(|n| n.rect());
        match tab {
            Some(tab) => {
                s.click(tab.center());
                s.steps(12);
            }
            None => println!("{name}: Reiter „Scans“ nicht gefunden"),
        }
        return;
    }
    if name == "touchportal" {
        let tab = s.first_named(&versekit_core::language::t("s_reiter_touchportal"));
        s.click(tab.center());
        s.steps(12);
        return;
    }
    if name == "signatur" {
        // The digit with the suspect pattern opened, the page scrolled to the cards of the pictures; the pointer
        // rests on one card, whose bin shows.
        let word = if english { "suspect" } else { "verdächtig" };
        let head = s.harness.query_all_by_label_contains(word).next().map(|n| n.rect());
        match head {
            Some(head) => {
                s.click(head.center());
                s.steps(12);
            }
            None => println!("{name}: Kopf mit „{word}“ nicht gefunden"),
        }
        s.hover(pos2(800.0, 400.0));
        s.harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -330.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        s.steps(12);
        // The pointer rests on the picture of 15,360 (the caption lies below it): its bin shows.
        match s.named("15,360").into_iter().chain(s.texts("15,360")).next() {
            Some(caption) => s.hover(pos2(caption.center().x, caption.min.y - 28.0)),
            // The caption is no node of its own: the place of the second picture in the scrolled page.
            None => s.hover(pos2(485.0, 555.0)),
        }
        s.steps(8);
        return;
    }
    if name == "hangarwerte" {
        // The page scrolled so that the card of the Cutlass Black stands in view (its name lies below the edge of
        // the window at first), then the pointer rests on its name: its base values in the hover.
        let Some(ship) = s.texts("Cutlass Black").first().copied() else {
            println!("{name}: Schiff „Cutlass Black“ nicht gefunden");
            return;
        };
        s.hover(pos2(800.0, 400.0));
        s.harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -(ship.min.y - 300.0).max(0.0)),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        s.steps(12);
        match s.texts("Cutlass Black").first().copied() {
            Some(ship) => {
                s.hover(ship.left_center() + vec2(6.0, 0.0));
                s.steps(12);
            }
            None => println!("{name}: Schiff „Cutlass Black“ nach dem Scrollen nicht gefunden"),
        }
        return;
    }
    if name == "faq-verkauf" {
        // The places of the search field, the amount field and the two views are printed, for the arrows drawn
        // on the picture.
        let fields = sorted(s.harness.query_all_by_role(Role::TextInput).map(|n| n.rect()).collect());
        let search = *fields.get(1).expect("Warensuche");
        let amount = *fields.get(2).expect("Mengenfeld");
        let places = s.first_named(&versekit_core::language::t("s_vk_ro_ansicht_orte"));
        let route = s.first_named(&versekit_core::language::t("s_vk_ro_ansicht_route"));
        println!("faq-verkauf suche {search:?}\nfaq-verkauf menge {amount:?}");
        println!("faq-verkauf orte {places:?}\nfaq-verkauf route {route:?}");
        return;
    }
    if name == "meinlager-verkauf" {
        // The purpose filter of the stock: only what lies there to sell.
        let all = versekit_core::language::t("s_ml_alle_zwecke");
        let sell = versekit_core::language::t("s_ml_verkaufen");
        match s.texts(&all).first().copied() {
            Some(combo) => {
                s.click(combo.center());
                match s.named(&sell).into_iter().chain(s.texts(&sell)).next() {
                    Some(option) => s.click(option.center()),
                    None => println!("{name}: Auswahl „{sell}“ nicht gefunden"),
                }
            }
            None => println!("{name}: Filter „{all}“ nicht gefunden"),
        }
        s.steps(8);
        return;
    }
    if name == "grafik" || name == "shader" {
        // The card of the shader cache below the graphics settings on the page Grafik, scrolled into view.
        let title = versekit_core::language::t("s_sc_titel");
        match s.texts(&title).into_iter().chain(s.named(&title)).next() {
            Some(card) => {
                s.hover(pos2(800.0, 500.0));
                s.harness.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, -(card.min.y - 470.0)),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            None => println!("{name}: Karte „{title}“ nicht gefunden"),
        }
        s.steps(12);
        // The page stops at its end with the row "Upscaling-Modell" half under the bar of the page: a little back,
        // so that the row stands whole and the card of the shader cache still in view.
        s.harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, 30.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        s.steps(12);
        return;
    }
    if name == "notiz-markdown" {
        // One made-up note: the title typed, the rest pasted as Markdown, so that the page turns it into its look.
        let new = versekit_core::language::t("s_nz_neu");
        match s.named(&new).into_iter().chain(s.texts(&new)).next() {
            Some(button) => s.click(button.center()),
            None => {
                println!("{name}: Knopf „{new}“ nicht gefunden");
                return;
            }
        }
        s.steps(4);
        let (title, body) = markdown_note(english);
        s.type_text(title);
        s.harness.key_press(egui::Key::Enter);
        s.steps(4);
        s.harness.event(egui::Event::Paste(body.to_string()));
        s.steps(8);
        let lead = versekit_core::language::t("s_nz_lead");
        if let Some(line) = s.texts(&lead).first().copied() {
            s.click(line.center());
        }
        s.steps(8);
        return;
    }
    if name == "notizen" {
        // Two made-up notes, the second one open: the page of the sample keeps none.
        let notes = if english {
            [
                "Hornet loadout\nTwo size 3 guns for the nose turret\nCheck the shield generator price in Area18",
                "Mining evening on Saturday\nMeet at Port Tressler, 8 pm\nFill up the Prospector\nCompare the refineries in Pyro afterwards",
            ]
        } else {
            [
                "Ausstattung Hornet\nZwei Waffen Größe 3 für den Nasenturm\nPreis des Schildgenerators in Area18 prüfen",
                "Mining-Abend am Samstag\nTreffpunkt Port Tressler, 20 Uhr\nProspector volltanken\nDanach die Raffinerien in Pyro vergleichen",
            ]
        };
        let new = versekit_core::language::t("s_nz_neu");
        for text in notes {
            match s.named(&new).into_iter().chain(s.texts(&new)).next() {
                Some(button) => s.click(button.center()),
                None => {
                    println!("{name}: Knopf „{new}“ nicht gefunden");
                    return;
                }
            }
            // A new note takes the cursor: the text goes straight in.
            s.steps(4);
            s.type_text(text);
        }
        // A click on the lead line of the page takes the cursor out of the text.
        let lead = versekit_core::language::t("s_nz_lead");
        if let Some(line) = s.texts(&lead).first().copied() {
            s.click(line.center());
        }
        s.steps(8);
        return;
    }
    if name == "meinlager" || name == "bergbau" || name == "herstellung" {
        // What is new on the page, unfolded: the yield of the refinery with its storage place, the nine methods of
        // the refinery side by side, the jobs at the fabricator. A folded head is found by the start of its text.
        let head = match name {
            "meinlager" => versekit_core::language::t("s_rf_titel"),
            "bergbau" => versekit_core::language::t("s_rm_alle"),
            _ => versekit_core::language::t("s_wb_titel"),
        };
        let found = s
            .harness
            .query_all_by(|n| n.label().or_else(|| n.value()).is_some_and(|v| v.starts_with(&head)))
            .map(|n| n.rect())
            .next();
        match found {
            Some(fold) => s.click(fold.center()),
            None => println!("{name}: Klappe „{head}“ nicht gefunden"),
        }
        s.steps(12);
        if name != "herstellung" {
            return;
        }
        // The recipe of one blueprint open beside the list: typed into the search of the blueprints (the wide field;
        // the narrow one above it is the name of a new job), then the hit below the field.
        let fields = sorted(s.harness.query_all_by_role(Role::TextInput).map(|n| n.rect()).collect());
        let Some(field) = fields.iter().find(|f| f.min.x > 240.0 && f.width() > 300.0).copied() else {
            println!("{name}: Suchfeld nicht gefunden, Seite ohne Auswahl");
            return;
        };
        s.click(field.center());
        // A cooler of the game data on the made-up installation, the cooler of the sample data on the sample page.
        for word in ["Glacier", "Frostline"] {
            s.type_text(word);
            s.steps(8);
            let hit = s
                .harness
                .query_all_by(|n| n.label().or_else(|| n.value()).is_some_and(|v| v.contains(word)))
                .map(|n| n.rect())
                .find(|r| r.min.y > field.max.y + 10.0);
            if let Some(hit) = hit {
                s.click(hit.center());
                s.steps(8);
                scroll_recipe(s);
                return;
            }
            for _ in 0..word.len() {
                s.harness.key_press(egui::Key::Backspace);
            }
            s.steps(4);
        }
        println!("{name}: kein Kühler gefunden, Seite ohne Auswahl");
        return;
    }
    if name == "beziehungen" {
        // One of the made-up handles marked as watched, so that all four stances stand in the list.
        use versekit_core::language::{Arg, t, tf};
        let label =
            tf("s_hq_handle_als", &[("haltung", Arg::Text(t("s_hq_beobachten"))), ("org", Arg::Text("Vex".into()))]);
        // The marks of the rows top to bottom; the handle Vex stands last.
        match s.named(&label).last().copied() {
            Some(mark) => s.click(mark.center()),
            None => println!("{name}: Markierung „{label}“ nicht gefunden"),
        }
        s.steps(8);
        return;
    }
    if name == "laeden" {
        // The shops of one place: the field "Ort oder Shop" below the search, then the cursor out of it.
        let fields = sorted(s.harness.query_all_by_role(Role::TextInput).map(|n| n.rect()).collect());
        let Some(field) = fields.iter().filter(|f| f.min.x > 240.0).nth(1).copied() else {
            println!("{name}: Feld „Ort oder Shop“ nicht gefunden");
            return;
        };
        s.click(field.center());
        s.type_text("Area 18");
        s.steps(8);
        s.harness.key_press(egui::Key::Escape);
        s.steps(4);
        let lead = versekit_core::language::t("s_ld_ort");
        if let Some(line) = s.texts(&lead).first().copied() {
            s.click(line.center());
        }
        s.steps(8);
        return;
    }
    if name == "hangar" {
        // The loadout of the first ship unfolded: its slots from the game data.
        let title = versekit_core::language::t("s_wk_titel");
        match s.texts(&title).into_iter().chain(s.named(&title)).next() {
            Some(fold) => {
                s.click(fold.center());
                s.steps(8);
                // The page scrolled so that the card of the ship stands near the top: the slots fill the picture.
                // The head of the fold stops low enough for the heading of the list and the line above the card
                // ("5 von 5 Schiffen …") to stand whole under the search field.
                s.hover(pos2(fold.center().x + 400.0, fold.center().y));
                s.harness.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    // `VERSEKIT_HANGAR_SCROLL`: points further down, to show the part of the list further below.
                    delta: vec2(
                        0.0,
                        -((fold.min.y - 346.0).max(0.0)
                            + std::env::var("VERSEKIT_HANGAR_SCROLL")
                                .ok()
                                .and_then(|v| v.parse::<f32>().ok())
                                .unwrap_or(0.0)),
                    ),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            None => println!("{name}: Ausstattung „{title}“ nicht gefunden"),
        }
        s.steps(12);
        return;
    }
    let search = match name {
        "bergung" => "Cutlass Black",
        "zerlegen" => "Aves Helmet",
        _ => return,
    };
    // The search of the page is the first text field right of the menu.
    let fields = sorted(s.harness.query_all_by_role(Role::TextInput).map(|n| n.rect()).collect());
    let Some(field) = fields.iter().find(|f| f.min.x > 240.0).copied() else {
        println!("{name}: Suchfeld nicht gefunden, Seite ohne Suche");
        return;
    };
    s.click(field.center());
    s.type_text(search);
    s.steps(8);
    // Enter takes the first suggestion: what a ship carries and what it is worth, or what a part gives back. A
    // click on the suggestion itself is no way: its list lies right under the field.
    s.harness.key_press(egui::Key::Enter);
    s.steps(4);
    // A ship is looked up in the background.
    s.wait_for_reading(name);
    s.steps(12);
}

/// One picture of the whole window model with `page` open on the page `key` (none: the start page), 1400 × 860
/// pixels, saved as `screenshot-<name>.png` (`-en` in English).
fn page_picture(dir: &str, english: bool, name: &str, key: Option<&'static str>, mut page: SamplePage) {
    // The stick map is taller than the window: its picture shows the whole map.
    // `VERSEKIT_KARTE_GROESSE` ("breite x höhe", e.g. "2400x1200") sets another size for it.
    // The report page is a little taller, so that the buttons for sending show.
    let size: egui::Vec2 = if name == "meldung" {
        vec2(1400.0, 1080.0)
    } else if name == "joystickkarte" {
        std::env::var("VERSEKIT_KARTE_GROESSE")
            .ok()
            .and_then(|text| {
                let (w, h) = text.split_once('x')?;
                Some(vec2(w.trim().parse().ok()?, h.trim().parse().ok()?))
            })
            .unwrap_or(vec2(1400.0, 2000.0))
    } else {
        vec2(1400.0, 860.0)
    };
    // The window as the program draws it: with its own title bar.
    page.use_own_frame(true);
    {
        let (mut installed, mut opened) = (false, false);
        // The page of the last frame: the window leaves a page that is not there in its state.
        let drawn = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let seen = std::rc::Rc::clone(&drawn);
        let harness = Harness::builder()
            .with_size(size)
            .with_pixels_per_point(SCALE)
            .with_max_steps(50)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .wgpu()
            .build_ui(move |ui| {
                if !installed {
                    versekit_ui::install(ui.ctx());
                    installed = true;
                    ui.ctx().request_repaint();
                    return;
                }
                if !opened {
                    if let Some(key) = key {
                        // A page without an entry in the menu ("Was ist neu") has no group.
                        let group = versekit_ui::sample::group_of_page(key).unwrap_or("");
                        page.open_page(ui.ctx(), key, group);
                    }
                    opened = true;
                }
                page.show(ui);
                page.page_key().clone_into(&mut seen.borrow_mut());
            });
        let mut s = Shots { dir: dir.to_string(), harness };
        s.steps(12);
        // What comes from the archive or the catalogue in the background is waited for before the page is used.
        s.wait_for_reading(name);
        touch(name, english, &mut s);
        // The notice about the bindings after the patch asks once: the picture shows the page behind it.
        if name == "belegung" {
            let later = s
                .harness
                .query_all_by_label_contains(&versekit_core::language::t("s_be_spaeter"))
                .next()
                .map(|n| n.rect());
            if let Some(at) = later {
                s.click(at.center());
                s.steps(12);
            }
        }
        // The stick map shows the stick whose button `VERSEKIT_KARTE_KNOPF` names (the text of the button).
        // Several buttons are named one after the other, separated by `|`.
        if name == "joystickkarte"
            && let Ok(labels) = std::env::var("VERSEKIT_KARTE_KNOPF")
        {
            for label in labels.split('|') {
                let at = s.first_named(label.trim());
                s.click(at.center());
                s.steps(12);
            }
        }
        for placeholder in ["s_mu_seite", "s_btv_noch_nicht"] {
            let line = versekit_core::language::t(placeholder);
            assert!(s.texts(&line).is_empty(), "{name}: the page shows the placeholder \"{line}\"");
        }
        let wanted = key.map_or("", versekit_ui::sample::page_shown_for);
        assert_eq!(
            drawn.borrow().as_str(),
            wanted,
            "{name}: the picture shows another page than the one it is named after"
        );
        s.require_data(name);
        // A picture of a hover keeps the pointer where it rests.
        if name != "hangarwerte" && name != "signatur" {
            s.harness.remove_cursor();
            s.steps(3);
        }
        let image = (0..5)
            .find_map(|_| {
                s.harness.render().ok().or_else(|| {
                    std::thread::sleep(std::time::Duration::from_millis(800));
                    None
                })
            })
            .expect("render");
        // `VERSEKIT_BILD_VOLL` keeps the picture at the resolution it was drawn at.
        let small = if std::env::var_os("VERSEKIT_BILD_VOLL").is_some() {
            image
        } else {
            image::imageops::resize(&image, size.x as u32, size.y as u32, image::imageops::FilterType::Lanczos3)
        };
        let file = format!("{}/screenshot-{name}{}.png", s.dir, if english { "-en" } else { "" });
        small.save(&file).expect("Bild speichern");
        println!("gespeichert: {file}");
    }
}

/// The two tabs of the overview on the sample page, three cards hidden, in windows 1000 and 1600 wide: the tab of the
/// cards with the biometrics card (two cells by three) at the top left of the tiles of one cell, the same with the
/// smallest card, then the tab "Anpassen" with the settings of the dashboard, the hidden cards and the telemetry
/// values the preset does not show. Saved as `pruefbild-uebersicht-<width>-reiter-karten.png`,
/// `pruefbild-uebersicht-<width>-biometrie-klein.png` and `pruefbild-uebersicht-<width>-reiter-anpassen.png` (`-en`
/// in English).
fn overview_tabs_pictures(dir: &str, english: bool) {
    let end = if english { "-en" } else { "" };
    for (width, name, card) in [
        (1000.0, "reiter-karten", (4, 6)),
        (1600.0, "reiter-karten", (4, 6)),
        (1000.0, "biometrie-klein", (1, 1)),
        (1600.0, "biometrie-klein", (1, 1)),
    ] {
        let mut page = SamplePage::preview();
        page.hide_last_tiles(3);
        page.set_biometrics_card(card.0, card.1);
        let mut s = Shots { dir: dir.to_string(), harness: harness(page, vec2(width, 1100.0)) };
        s.steps(12);
        let name = format!("{width}-{name}");
        s.snap(&format!("pruefbild-uebersicht-{name}{end}"), None);
        if name.ends_with("reiter-karten") && width < 1100.0 {
            let tab = versekit_core::language::t("s_ub_reiter_anpassen");
            let at = s.first_named(&tab);
            s.click(at.center());
            s.steps(8);
            s.snap(&format!("pruefbild-uebersicht-{width}-reiter-anpassen{end}"), None);
        }
    }
}

/// A check picture of the colours of a value on the tiles of the overview: one row per scheme (krt, kontrast, glut,
/// original), each with thirst at a good, a yellow, an orange and a red level and the pressure at its good middle.
/// Named `pruefbild-gut-gruen-kacheln.png`.
fn good_green_picture(dir: &str, english: bool) {
    use versekit_core::telemetry::catalog::{self, Reading};
    use versekit_core::telemetry::warnings::Limits;
    const CELL: f32 = 130.0;
    const GAP: f32 = 8.0;
    const LABEL: f32 = 96.0;
    const HEAD: f32 = 26.0;
    let schemes = ["krt", "kontrast", "glut", "original"];
    let values = [("durst", 0.82), ("durst", 0.35), ("durst", 0.18), ("durst", 0.08), ("druck", 1.0)];
    let size = vec2(LABEL + values.len() as f32 * (CELL + GAP) + GAP, HEAD + schemes.len() as f32 * (CELL + GAP) + GAP);
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(SCALE)
        .with_max_steps(50)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui(move |ui| {
            if !installed {
                versekit_ui::install(ui.ctx());
                installed = true;
                ui.ctx().request_repaint();
                return;
            }
            ui.painter().rect_filled(ui.max_rect(), 0.0, egui::Color32::from_rgb(0x0a, 0x10, 0x1c));
            let stripe = Rect::from_min_size(pos2(0.0, 0.0), vec2(size.x, HEAD - 4.0));
            ui.painter().rect_filled(stripe, 0.0, egui::Color32::from_rgb(0xb0, 0x10, 0x10));
            ui.painter().text(
                stripe.center(),
                egui::Align2::CENTER_CENTER,
                "PRÜFBILD · gut / gelb / orange / rot (Durst 82 · 35 · 18 · 8 %) · Druck 1 atm",
                egui::FontId::proportional(13.0),
                egui::Color32::WHITE,
            );
            for (row, id) in schemes.iter().enumerate() {
                let scheme = versekit_core::theme::by_id(id).expect("scheme");
                let top = HEAD + row as f32 * (CELL + GAP);
                let band = Rect::from_min_size(pos2(0.0, top - GAP / 2.0), vec2(size.x, CELL + GAP));
                ui.painter().rect_filled(band, 0.0, versekit_ui::color(scheme.bg));
                ui.painter().text(
                    pos2(GAP, top + CELL / 2.0),
                    egui::Align2::LEFT_CENTER,
                    *id,
                    egui::FontId::proportional(15.0),
                    versekit_ui::color(scheme.fg),
                );
                for (column, (key, value)) in values.iter().enumerate() {
                    let entry = catalog::entry(key).expect("value of the catalogue");
                    let at = Rect::from_min_size(pos2(LABEL + column as f32 * (CELL + GAP), top), vec2(CELL, CELL));
                    ui.painter().rect_filled(at, 8.0, versekit_ui::color(scheme.surface));
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at.shrink(6.0)));
                    versekit_ui::telemetry_board::reading_tile(
                        &mut child,
                        scheme,
                        entry,
                        Some(Reading::Number(*value)),
                        &Limits::default(),
                    );
                }
            }
        });
    harness.run_steps(12);
    harness.remove_cursor();
    harness.run_steps(3);
    let image = (0..5)
        .find_map(|_| {
            harness.render().ok().or_else(|| {
                std::thread::sleep(std::time::Duration::from_millis(800));
                None
            })
        })
        .expect("render");
    let file = format!("{dir}/pruefbild-gut-gruen-kacheln{}.png", if english { "-en" } else { "" });
    image.save(&file).expect("Bild speichern");
    println!("gespeichert: {file}");
}

/// The notice of an armistice zone in the overlay: two windows side by side on a plain dark ground, the left one
/// after leaving a zone, the right one after entering one, each with a find above the notice. Named
/// `screenshot-overlay-schutzzone.png`, in English `screenshot-overlay-schutzzone-en.png`.
fn zone_picture(dir: &str, english: bool) {
    use versekit_core::armistice::Zone;
    use versekit_core::blueprints::kind_readable;
    use versekit_core::language::Phrase;
    use versekit_core::overlay::{BarSide, DEFAULT_WIDTH, Message, Row, Rows, Shown};
    use versekit_ui::overlay::{self, Pane, View};
    const MARGIN: f32 = 12.0;
    const HEIGHT: f32 = 134.0;
    let scheme = versekit_core::theme::current();
    let extras = website_extras();
    let mut rows = Rows::default();
    rows.push(
        Row::Found {
            name: "Pembroke Helmet".into(),
            kind: kind_readable("Char_Armor_Helmet"),
            code: "S1".into(),
            time: "20:41:07".into(),
            caught_up: false,
        },
        overlay::DEFAULT_ROWS,
    );
    let status = Message::Phrase(Phrase::new("ov_status").with("0", 486).with("1", "20:44:52"));
    let width = DEFAULT_WIDTH as f32;
    let size = vec2(width * 2.0 + MARGIN * 3.0, HEIGHT + 2.0 * MARGIN);
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(SCALE)
        .with_max_steps(50)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui(move |ui| {
            if !installed {
                versekit_ui::install(ui.ctx());
                installed = true;
                ui.ctx().request_repaint();
                return;
            }
            ui.painter().rect_filled(ui.max_rect(), 0.0, egui::Color32::from_rgb(0x0a, 0x10, 0x1c));
            for (column, zone) in [(0.0, Zone::Left), (1.0, Zone::Entered)] {
                let view = View {
                    scheme,
                    shown: Shown::Open,
                    rows: &rows,
                    contracts: &[],
                    contracts_max: 10,
                    behind: Default::default(),
                    bounty_line: true,
                    report_line: None,
                    channel: None,
                    hidden: None,
                    refinery: &[],
                    bank: &[],
                    launcher: true,
                    status: &status,
                    location: None,
                    shard: Some("euw1b"),
                    shard_hint: None,
                    signature: None,
                    demand: None,
                    update: None,
                    update_days: None,
                    zone: Some(zone),
                    game: true,
                    locked: false,
                    bar: BarSide::Bottom,
                    anchored: (true, false),
                    opacity: 1.0,
                    extras: &extras,
                    menu: true,
                    drag_under_buttons: false,
                    hangar: None,
                    hints_outside: false,
                    cooldowns: &[],
                    parts: overlay::Parts::only(Pane::Other),
                    tabs: Some(&WEBSITE_TABS),
                    tab: Pane::Other,
                    dashboard: None,
                    telemetry: None,
                    compass: None,
                    compass_inside: false,
                };
                let at = Rect::from_min_size(pos2(MARGIN + column * (width + MARGIN), MARGIN), vec2(width, HEIGHT));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at));
                child.set_clip_rect(at);
                show_with_tabs(&mut child, &view);
            }
        });
    harness.run_steps(12);
    harness.remove_cursor();
    harness.run_steps(3);
    let image = (0..5)
        .find_map(|_| {
            harness.render().ok().or_else(|| {
                std::thread::sleep(std::time::Duration::from_millis(800));
                None
            })
        })
        .expect("render");
    let file = format!("{dir}/screenshot-overlay-schutzzone{}.png", if english { "-en" } else { "" });
    image.save(&file).expect("Bild speichern");
    println!("gespeichert: {file}");
}

/// The pictures for checking the work of 5.1.4 by eye, without a window on any screen and at the full pixel size
/// (`pruefbild-<name>.png`): the own title bar at rest and with the pointer on the maximize button, the page General
/// with the group Privacy, the notes page and the stock page.
fn review_pictures(dir: &str) {
    let window = vec2(1226.0, 548.0);
    // The title bar of its own.
    let mut page = SamplePage::preview_still();
    page.use_own_frame(true);
    let mut s = Shots { dir: dir.to_string(), harness: harness(page, window) };
    s.steps(10);
    let bar = Rect::from_min_size(pos2(0.0, 0.0), vec2(window.x, 64.0));
    s.snap("pruefbild-titelleiste", Some(bar));
    let big = s.first_named(&versekit_core::language::t("s_fk_gross"));
    s.hover(big.center());
    let image = s.harness.render().expect("render");
    image::imageops::crop_imm(&image, 0, 0, (window.x * SCALE) as u32, (64.0 * SCALE) as u32)
        .to_image()
        .save(format!("{dir}/pruefbild-titelleiste-maximieren.png"))
        .expect("Bild speichern");
    println!("gespeichert: pruefbild-titelleiste-maximieren");
    // Pages that are shown tall enough to see all of them.
    for (name, key) in [("allgemein", "hf_allgemein"), ("notizen", "hf_notizen"), ("meinlager", "hf_meinlager")] {
        let mut page = SamplePage::preview_still();
        let mut opened = false;
        let mut installed = false;
        let harness = Harness::builder()
            .with_size(vec2(1300.0, 1500.0))
            .with_pixels_per_point(SCALE)
            .with_max_steps(50)
            .with_accessibility_check(false)
            .wgpu()
            .build_ui(move |ui| {
                if !installed {
                    versekit_ui::install(ui.ctx());
                    installed = true;
                    ui.ctx().request_repaint();
                    return;
                }
                if !opened {
                    let group = versekit_ui::sample::group_of_page(key).unwrap_or("");
                    page.open_page(ui.ctx(), key, group);
                    opened = true;
                }
                page.show(ui);
            });
        let mut s = Shots { dir: dir.to_string(), harness };
        s.steps(14);
        s.snap(&format!("pruefbild-{name}"), None);
    }
}

/// What VerseKit kept of the bindings before the patch: a few keys the file of the game no longer holds, so that the
/// page "Steuerung" offers to put them back.
fn lost_bindings(paths: &versekit_core::paths::Paths) {
    use versekit_core::joysticks_carry::{Held, remember};
    let held = |action: &str, group: &str, line: &str| Held {
        action: action.to_string(),
        group: group.to_string(),
        lines: vec![line.to_string()],
        extras: Vec::new(),
    };
    let before = vec![
        held("v_toggle_all_doorlocks", "spaceship_general", "js1_button5"),
        held("v_toggle_landing_system", "spaceship_movement", "js1_button7"),
        held("v_toggle_vtol", "spaceship_movement", "js2_button3"),
        held("v_flightready", "spaceship_general", "kb1_lalt+r"),
    ];
    assert!(remember(paths, "LIVE", "vor-dem-patch", "0:0", before), "Belegungen nicht gemerkt");
}

/// A made-up catalog with the blueprints of two accounts: the page "Bauplan-Katalog" shows the switch "Account:".
fn second_account(paths: &versekit_core::paths::Paths) {
    use versekit_core::account_stock::AccountStock;
    use versekit_core::collection::{Collection, NoCatalog, NoExports, now_text};
    use versekit_core::logscan::Identity;
    struct NoNames;
    impl versekit_core::phrases::EnglishNames for NoNames {
        fn english_names(&self, _name: &str) -> Vec<String> {
            Vec::new()
        }
    }
    const PARTS: [(&str, &str, &str); 8] = [
        ("a", "Arrowhead Sniper Rifle", "Rifle"),
        ("b", "Glacier", "Cooler"),
        ("c", "Pembroke Helmet", "Helmet"),
        ("d", "Morozov-SH Helmet", "Helmet"),
        ("e", "Arclight Pistol", "Pistol"),
        ("f", "Lumin V SMG", "SMG"),
        ("g", "FR-66 Shield", "Shield"),
        ("h", "Atlas Drive", "QuantumDrive"),
    ];
    let list: Vec<String> =
        PARTS.iter().map(|(id, name, kind)| format!("\"{id}\": {{\"n\": \"{name}\", \"a\": \"{kind}\"}}")).collect();
    std::fs::write(
        paths.app_file(versekit_core::catalog_cache::CACHE_FILE),
        format!("{{\"version\": \"5.0.0\",\"bauplaene\": {{{}}}}}", list.join(", ")),
    )
    .expect("Katalog");
    paths.set_setting(versekit_core::logsource::ACCOUNT_SETTING, versekit_core::jsonio::Value::str(install::player()));
    let collection = Collection { paths, catalog: &NoCatalog, names: &NoNames, exports: &NoExports, clock: now_text };
    let mut stock = AccountStock::load(paths);
    let second = Identity { handle: Some(install::second_player().into()), id: None };
    for (_, name, _) in PARTS.iter().take(3) {
        stock.add(&collection, &second, name, "log", None);
    }
    stock.save(paths).expect("zweiter Account");
}

/// The pages that read the game folder and the data folder: `echt` draws them on a made-up installation.
const REAL_PAGES: [(&str, &str); 23] = [
    ("hangar", "hf_hangar"),
    ("hangarwerte", "hf_hangar"),
    ("bergung", "hf_bergung"),
    ("zerlegen", "hf_bergung"),
    ("wasistneu", "hf_wasistneu"),
    ("auftragstexte", "hf_spiel"),
    ("uebersetzung", "hf_uebersetzung"),
    ("grafik", "hf_grafik"),
    ("blickwinkel", "hf_blickwinkel"),
    ("joysticks", "hf_joysticks"),
    ("achsen", "hf_achsen"),
    ("shader", "hf_shader"),
    ("module", "hf_module"),
    ("startprogramme", "hf_startprogramme"),
    ("laeden", "hf_laeden"),
    ("verkauf", "hf_verkauf"),
    ("bestand", "hf_sichern"),
    ("ueber", "hf_ueber"),
    // The keyboard map and the question after a patch need the action names of the game: only with
    // `--p4k=<Data.p4k>` (public game data, read only).
    ("tastaturkarte", "hf_joysticks"),
    ("joystickkarte", "hf_joysticks"),
    ("belegung", "hf_joysticks"),
    // The catalog with a second account: made-up blueprint lists for both.
    ("konten", "hf_liste"),
    // The jobs at the fabricator are kept in the data folder: the page needs the made-up installation. Last,
    // because opening it folds groups of the menu, and the folding is kept for the pages after it.
    ("herstellung", "hf_herstellung"),
];

/// The pictures of the pages that read the game folder and the data folder, on a made-up installation
/// (`install.rs`): the window model on real data, with nothing of the computer touched. Named as the website takes
/// them, like [`website_pictures`].
fn real_pictures(
    dir: &str,
    english: bool,
    only: Option<&str>,
    market: Option<&std::path::Path>,
    archive: Option<&std::path::Path>,
) {
    let (tmp, host) = install::build(SETTINGS_OF_4_12, market);
    // A hangar file of one's own in place of the made-up fleet (the loadout pictures of one ship).
    if let Ok(file) = std::env::var("VERSEKIT_HANGAR_DATEI") {
        let target = versekit_core::paths::Paths::new(host.clone()).app_file(versekit_core::hangar::FILE);
        if let Err(e) = std::fs::copy(&file, &target) {
            println!("Hangar-Datei {file} nicht übernommen: {e}");
        }
    }
    {
        // Three made-up jobs at the fabricator, entered a while ago: two run, one waits.
        let paths = versekit_core::paths::Paths::new(host.clone());
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
        for (job, minutes, ago) in
            [("Arclight Pistol", 45, 30.0), ("Pembroke Helmet", 90, 25.0), ("Morozov-SH Helmet", 30, 20.0)]
        {
            if let Err(e) = versekit_core::workbench_jobs::add(&paths, job, minutes * 60, now - ago * 60.0) {
                println!("Fabrikator-Auftrag {job} nicht eingetragen: {e:?}");
            }
        }
    }
    for (name, key) in REAL_PAGES {
        if only.is_some_and(|only| only != name) {
            continue;
        }
        let mut page_host = host.clone();
        if matches!(name, "tastaturkarte" | "joystickkarte" | "belegung") && archive.is_some() {
            // The archive named with `--p4k` lies outside the made-up game folder: the picture may read it while
            // the game of the player runs. Only this made-up host gets the switch; the program stays locked.
            let home = page_host.var("USERPROFILE").unwrap_or_default().to_string();
            page_host.set_var(versekit_core::paths::ENV_TEST_MACHINE, &home);
            page_host.set_var(versekit_core::archive_lock::ENV_READ_DESPITE_GAME, "1");
        }
        let paths = versekit_core::paths::Paths::new(page_host);
        if matches!(name, "tastaturkarte" | "joystickkarte" | "belegung") {
            let Some(archive) = archive else {
                println!("{name}: übersprungen, braucht --p4k=<Data.p4k>");
                continue;
            };
            paths.set_given_archive(&archive.to_string_lossy(), versekit_core::given::GivenBy::CommandLine);
        }
        // The tab of the page "Steuerung": the map for its own picture, the bindings otherwise.
        let view = if matches!(name, "tastaturkarte" | "joystickkarte") { name } else { "belegung" };
        paths.set_setting("steuerung_ansicht", versekit_core::jsonio::Value::str(view));
        if name == "belegung" {
            lost_bindings(&paths);
        }
        if name == "konten" {
            second_account(&paths);
        }
        let keep = paths.app_file(versekit_core::joysticks_carry::KEEP_FILE);
        let mut page = SamplePage::with_settings(paths);
        // The made-up installation lies in a throwaway folder; the picture names a usual one.
        page.show_data_folder_as(r"C:\Users\Name\AppData\Roaming\VerseKit");
        page_picture(dir, english, name, Some(key), page);
        if name == "belegung" {
            let _ = std::fs::remove_file(keep);
        }
    }
    drop(tmp);
}

/// The tab Signatur of the mining page on a made-up installation: the scanner on, a few pictures taught (several of
/// one number among them) and one suspect pattern. Named `screenshot-signatur.png`, in English
/// `screenshot-signatur-en.png`. `market` as for [`real_pictures`]: without it the catalog loads and its bar stands
/// at the foot of the picture.
fn signature_picture(dir: &str, english: bool, market: Option<&std::path::Path>) {
    use versekit_core::jsonio::{self, Value};
    use versekit_core::signature_scan::{self as scan, ByVariant, Gray, Variant};
    const CROPS: &str = include_str!("../../../crates/versekit-core/tests/data/signatur-pruefbilder.json");
    let (tmp, host) = install::build(SETTINGS_OF_4_12, market);
    let paths = versekit_core::paths::Paths::new(host.clone());
    paths.set_setting(versekit_core::signature_watch::SETTING, Value::Bool(true));
    let files = scan::OwnFiles::in_folder(|name| paths.app_file(name));
    let folder = std::path::Path::new(&files.shared).parent().map(|p| p.to_string_lossy().into_owned());
    let samples = format!("{}/{}", folder.unwrap_or_default().trim_end_matches(['/', '\\']), scan::SAMPLE_FOLDER);
    let file = jsonio::loads(CROPS).expect("Prüfbilder");
    let Some(Value::Object(images)) = file.get("bilder") else { panic!("bilder") };
    let mut taught = 0;
    for (key, raster) in images {
        let Value::Array(rows) = raster else { continue };
        let (mut data, mut w) = (Vec::new(), 0);
        for row in rows {
            let Value::Array(row) = row else { continue };
            w = row.len();
            data.extend(row.iter().map(|v| if let Value::Int(v) = v { v.parse::<u8>().unwrap_or(0) } else { 0 }));
        }
        let number: String = key.split('#').next().unwrap_or("").chars().filter(char::is_ascii_digit).collect();
        let gray = Gray::new(w, rows.len(), data);
        let known = scan::templates_by_variant(scan::SHIPPED_TEMPLATES, &files);
        let images = ByVariant::both(Some(gray));
        if scan::learn_variants(&images, &number, Some(Variant::Green), &known, &files, &samples).is_ok() {
            taught += 1;
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if taught == 9 {
            break;
        }
    }
    // One pattern too wide for a digit, as a name or a speed leaves it.
    let own_file = files.of(Variant::Green).to_string();
    let mut file = scan::own::OwnFile::open(&own_file).expect("Muster");
    let mut block = [0u8; scan::NORM_W * scan::NORM_H];
    for y in 4..16 {
        for x in 0..scan::NORM_W {
            block[y * scan::NORM_W + x] = 1;
        }
    }
    file.add(scan::own::Kind::Taught, '4', &block, None, 24);
    file.save(&own_file).expect("speichern");
    let mut page = SamplePage::with_settings(paths);
    page.open_mining_tab(2);
    page_picture(dir, english, "signatur", Some("hf_bergbau"), page);
    drop(tmp);
}

/// The pictures of the pages that need a connection to the Basetool (the unit demand, the unit storage, the
/// connection itself): the window model with the demonstration Basetool of the program, logged in and with the
/// switches of those pages on. Nothing goes out; the folder of the connection is a throwaway one.
fn connected_pictures(dir: &str, english: bool, only: Option<&str>) {
    use versekit_core::basetool::demo::DemoLogin;
    use versekit_core::basetool::scopes::{SETTING_DEMAND, SETTING_JOBORDERS, SETTING_ORGSTOCK};
    use versekit_ui::basetool_page::Wire;
    let pages: [(&str, &str); 4] = [
        ("bedarf", "hf_bedarf"),
        ("staffellager", "hf_staffellager"),
        ("basetool", "k_basetool_verbindung"),
        // The orders of the Basetool with the member as the one who works on them.
        ("auftraege-bt", "hf_auftraege_bt"),
    ];
    let folder = std::env::temp_dir().join(format!("vk-bilder-basetool-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    for (name, key) in pages {
        if only.is_some_and(|only| only != name) {
            continue;
        }
        if name == "basetool" {
            // The demonstration Basetool lacks most areas; the stand-in of the tests has every one of them.
            let mut page = SamplePage::preview_still();
            page.connect_wire(every_area_wire(&folder.join("abgleiche").to_string_lossy()));
            page_picture(dir, english, name, Some(key), page);
            continue;
        }
        if name == "auftraege-bt" {
            // The demonstration Basetool answers no job orders: this picture takes the stand-in of the tests.
            let mut page = SamplePage::preview_still();
            page.connect_wire(job_order_wire(&folder.join("auftraege").to_string_lossy(), english));
            page_picture(dir, english, name, Some(key), page);
            continue;
        }
        let wire = Wire::in_folder(&folder.to_string_lossy(), false);
        wire.demo.as_ref().expect("Demo-Basetool").script_login(DemoLogin::Approve, 1);
        wire.sync.set_setting(SETTING_DEMAND, versekit_core::jsonio::Value::Bool(true));
        wire.sync.set_setting(SETTING_ORGSTOCK, versekit_core::jsonio::Value::Bool(true));
        wire.sync.set_setting(SETTING_JOBORDERS, versekit_core::jsonio::Value::Bool(true));
        wire.sync.connect();
        let end = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !wire.sync.connection().connected() && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(wire.sync.connection().connected(), "keine Verbindung zum Demo-Basetool");
        wire.sync.pass_now().expect("Abgleich");
        let mut page = SamplePage::preview_still();
        page.connect_wire(wire);
        page_picture(dir, english, name, Some(key), page);
    }
    let _ = std::fs::remove_dir_all(folder);
}

/// A connection in memory with every right and every area switched on (`ExchangeDouble`).
fn every_area_wire(folder: &str) -> versekit_ui::basetool_page::Wire {
    use versekit_core::basetool::exchange_double::ExchangeDouble;
    use versekit_core::basetool::scopes;
    let double = std::sync::Arc::new(ExchangeDouble::new());
    let rights: Vec<&str> = [
        scopes::SCOPES_BLUEPRINTS,
        scopes::SCOPES_STOCK,
        scopes::SCOPES_HANGAR,
        scopes::SCOPES_DEMAND,
        scopes::SCOPES_ORGUNITS,
        scopes::SCOPES_ORGSTOCK,
        scopes::SCOPES_REFINERY,
        scopes::SCOPES_BANK,
        scopes::SCOPES_BANK_REQUEST,
        scopes::SCOPES_DEMAND_DETAILS,
        scopes::SCOPES_ORGSTOCK_DETAILS,
        scopes::SCOPES_ORGSTOCK_WRITE,
        scopes::SCOPES_JOBORDERS,
    ]
    .concat();
    double.set_rights(&rights);
    for name in ["Arclight Pistol", "Pembroke Helmet", "Morozov-SH Helmet"] {
        double.add_blueprint(name, false, None);
    }
    for (material, amount) in [("Agricium", 32.0), ("Titanium", 24.0), ("Laranite", 12.0)] {
        double.set_lot(material, "Area18", 500, false, amount);
    }
    for ship in ["Drake Cutter", "MISC Prospector"] {
        double.add_ship(ship, None, versekit_core::jsonio::Value::Null, "");
    }
    let wire = versekit_ui::basetool_page::Wire::over_double(&double, folder);
    for setting in [
        scopes::SETTING_BLUEPRINTS,
        scopes::SETTING_STOCK,
        scopes::SETTING_SHIPS,
        scopes::SETTING_DEMAND,
        scopes::SETTING_ORGSTOCK,
        scopes::SETTING_REFINERY,
        scopes::SETTING_BANK,
        scopes::SETTING_JOBORDERS,
    ] {
        wire.sync.set_setting(setting, versekit_core::jsonio::Value::Bool(true));
    }
    // A pass brings the granted rights; an area the stand-in does not serve does not matter here.
    if let Err(e) = wire.sync.pass_now() {
        println!("Abgleich: {e:?}");
    }
    wire
}

/// A connection with made-up job orders, kept in memory only (`ExchangeDouble`).
fn job_order_wire(folder: &str, english: bool) -> versekit_ui::basetool_page::Wire {
    use versekit_core::basetool::exchange_double::ExchangeDouble;
    use versekit_core::basetool::scopes::SETTING_JOBORDERS;
    let double = std::sync::Arc::new(ExchangeDouble::new());
    double.set_rights(&[
        "exchange.blueprints.read",
        "exchange.blueprints.write",
        "exchange.stock.read",
        "exchange.stock.write",
        "exchange.hangar.read",
        "exchange.hangar.write",
        "exchange.orgunits.read",
        "exchange.joborders.read",
    ]);
    const ORDERS: [&str; 3] = [
        r#"{"number": 418, "kind": "MATERIAL", "status": "IN_PROGRESS", "requestingUnit": {"name": "Nova"},
            "responsibleUnit": {"name": "Logistik"}, "relations": ["requesting", "assignee"],
            "comment": "Bitte nach Area18", "materials": [
              {"material": {"name": "Agricium"}, "unit": "SCU", "handedOver": 12.5, "requested": 32},
              {"material": {"name": "Titanium"}, "unit": "SCU", "handedOver": 24, "requested": 24}]}"#,
        r#"{"number": 415, "kind": "ITEM", "status": "OPEN", "requestingUnit": {"name": "Nova"},
            "responsibleUnit": {"name": "Fertigung"}, "relations": ["requesting"], "items": [
              {"item": {"name": "Pembroke Helmet"}, "delivered": 2, "ordered": 6}]}"#,
        r#"{"number": 409, "kind": "AUEC", "status": "IN_PROGRESS", "requestingUnit": {"name": "Nova"},
            "responsibleUnit": {"name": "Logistik"}, "relations": ["requesting", "supporting"],
            "netHandedOver": 350000, "target": 1000000}"#,
    ];
    for (index, order) in ORDERS.iter().enumerate() {
        let order = if english {
            order
                .replace("Bitte nach Area18", "Please to Area18")
                .replace("Logistik", "Logistics")
                .replace("Fertigung", "Production")
        } else {
            (*order).to_string()
        };
        double.add_job_order(&format!("auftrag-{index}"), versekit_core::jsonio::loads(&order).expect("Auftrag"));
    }
    let wire = versekit_ui::basetool_page::Wire::over_double(&double, folder);
    wire.sync.set_setting(SETTING_JOBORDERS, versekit_core::jsonio::Value::Bool(true));
    // A pass brings the granted rights; an area the stand-in does not serve does not matter here.
    if let Err(e) = wire.sync.pass_now() {
        println!("Abgleich: {e:?}");
    }
    assert!(wire.sync.job_orders_visible(), "Aufträge nicht freigegeben");
    wire
}

/// The title and the Markdown of the made-up note of the picture `notiz-markdown`.
fn markdown_note(english: bool) -> (&'static str, &'static str) {
    if english {
        (
            "Mining evening on Saturday",
            "Meet at **Port Tressler** at *8 pm*.\n\n- Fill up the Prospector\n- Check the lasers\n- ~~Rent a second ship~~\n\n| Who | Ship |\n|---|---|\n| Pilot | Prospector |\n| Escort | Gladius |\n",
        )
    } else {
        (
            "Mining-Abend am Samstag",
            "Treffpunkt **Port Tressler** um *20 Uhr*.\n\n- Prospector volltanken\n- Laser prüfen\n- ~~Zweites Schiff mieten~~\n\n| Wer | Schiff |\n|---|---|\n| Pilot | Prospector |\n| Begleitschutz | Gladius |\n",
        )
    }
}

/// The pictures of the page "Darstellung" in each colour scheme, named `screenshot-farbschema-<scheme>.png` as the
/// tour of the website takes them.
fn scheme_pictures(dir: &str, english: bool) {
    for scheme in ["original", "krt", "eis", "blau", "nebel", "glut", "kontrast"] {
        assert!(versekit_core::theme::set_current(scheme), "Farbschema {scheme} unbekannt");
        let name = format!("farbschema-{scheme}");
        page_picture(dir, english, &name, Some("hf_darstellung"), SamplePage::preview_still());
    }
}

/// The check picture of the helmet reminder: the tabbed overlay draws the line of the helmet below the warning of the
/// telemetry.
static HELMET_PICTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The bar that asks for the permission of the Stream Deck, cut to its own size: `freigabe.png`, in English
/// `freigabe-en.png`.
fn permission_bar_picture(dir: &str, english: bool) {
    use versekit_core::language::t;
    let scheme = versekit_core::theme::current();
    let bar = std::sync::Arc::new(std::sync::Mutex::new(Rect::NOTHING));
    let drawn = bar.clone();
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(vec2(560.0, 60.0))
        .with_pixels_per_point(SCALE)
        .with_max_steps(50)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui(move |ui| {
            if !installed {
                versekit_ui::install(ui.ctx());
                installed = true;
                ui.ctx().request_repaint();
                return;
            }
            versekit_ui::apply(ui.ctx(), scheme);
            let (message, now, later) = (t("sd_fg_leiste"), t("sd_fg_ja"), t("hf_update_spaeter"));
            let texts = versekit_ui::settings::UpdateTexts {
                message: &message,
                update: &now,
                news: &later,
                update_blocked: None,
                urgent: false,
            };
            let at = ui.scope(|ui| versekit_ui::settings::keys_bar(ui, scheme, &texts)).response.rect;
            *drawn.lock().expect("place of the bar") = at;
        });
    harness.run_steps(12);
    harness.remove_cursor();
    harness.run_steps(3);
    let image = (0..5)
        .find_map(|_| {
            harness.render().ok().or_else(|| {
                std::thread::sleep(std::time::Duration::from_millis(800));
                None
            })
        })
        .expect("render");
    let at = *bar.lock().expect("place of the bar");
    assert!(at.height() > 0.0 && at.height() < 48.0, "the bar stands in one line: {at:?}");
    let cut = |v: f32| (v * SCALE).round() as u32;
    let image =
        image::imageops::crop_imm(&image, cut(at.min.x), cut(at.min.y), cut(at.width()), cut(at.height())).to_image();
    let file = format!("{dir}/freigabe{}.png", if english { "-en" } else { "" });
    image.save(&file).expect("Bild speichern");
    println!("gespeichert: {file}");
}

/// The tabs of the overlay as the website pictures show them.
const WEBSITE_TABS: [versekit_ui::overlay::Pane; 5] = {
    use versekit_ui::overlay::Pane;
    [Pane::Blueprints, Pane::Contracts, Pane::Dashboard, Pane::Logs, Pane::Other]
};

/// The buttons of the overlay bar as the program has them: the scanner and its teaching, the memos, the bell.
fn website_extras() -> Vec<versekit_ui::overlay::Extra> {
    use versekit_ui::overlay::{Action, Extra, Tone};
    [
        ("eye", "hinweis_scanner_an", Tone::Lit),
        ("graduation-cap", "hinweis_anlernen", Tone::Normal),
        ("sticky-note", "s_nz_draussen_ausblenden", Tone::Normal),
        ("bell", "hinweis_versionen", Tone::Normal),
    ]
    .into_iter()
    .map(|(icon, hint, tone)| {
        let meaning = versekit_core::language::t(hint);
        Extra { action: Action::Extra(icon), icon, meaning, id: icon, tone }
    })
    .collect()
}

/// Draws the overlay of a website picture and fails when it has no row of tabs.
fn show_with_tabs(ui: &mut egui::Ui, view: &versekit_ui::overlay::View) {
    let out = versekit_ui::overlay::show(ui, view);
    assert!(!out.tab_rects.is_empty(), "website picture of the overlay without tabs");
}

/// The pictures of the overlay: the real window (`overlay::show`) with its tabs and the bar at the bottom, open on
/// made-up contracts and values, drawn at twice the size on a plain dark ground. Named as the website takes them:
/// `screenshot-overlay.png`, `screenshot-overlay-dashboard.png` and `telemetrie-overlay.png`, in English with `-en`.
fn overlay_picture(dir: &str, english: bool) {
    use versekit_ui::overlay::Pane;
    overlay_picture_as(dir, english, Pane::Contracts, false);
    overlay_picture_as(dir, english, Pane::Dashboard, false);
    overlay_picture_as(dir, english, Pane::Dashboard, true);
}

/// The pictures of the two views of the dashboard: 0 off, 1 in the overlay, 2 pulled out, 3 pulled out under the
/// pointer; plus 10 for the view with rows.
static DASHBOARD_PICTURE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The overlay window on the tab `tab`: "Contracts" with made-up running contracts, "Dashboard" with a warning of the
/// telemetry and the small tiles of the sample values; `compass` adds the compass band and tiles of the ranges and of
/// the compass.
fn overlay_picture_as(dir: &str, english: bool, tab: versekit_ui::overlay::Pane, compass: bool) {
    use versekit_core::blueprints::kind_readable;
    use versekit_core::language::{Arg, Phrase, t, tf};
    use versekit_core::live_contracts::Line as ContractLine;
    use versekit_core::overlay::{BarSide, DEFAULT_WIDTH, Message, Row, Rows, Shown};
    use versekit_core::telemetry::catalog::{self, Reading};
    use versekit_core::telemetry::{look, warnings::Limits};
    use versekit_ui::overlay::{self, Pane, View};
    // Ground around the window, in points: the corner marks of the window stand on it.
    const MARGIN: f32 = 12.0;
    // The window as tall as its content needs.
    const HEIGHT: f32 = 240.0;
    let scheme = versekit_core::theme::current();
    let mut rows = Rows::default();
    for row in [
        Row::Found {
            name: "Arclight Pistol".into(),
            kind: kind_readable("WeaponPersonal"),
            code: "S1".into(),
            time: "20:12:33".into(),
            caught_up: false,
        },
        Row::Found {
            name: "Pembroke Helmet".into(),
            kind: kind_readable("Char_Armor_Helmet"),
            code: "S2".into(),
            time: "20:41:07".into(),
            caught_up: false,
        },
        Row::Catalog {
            name: "Zephyr".into(),
            kind: kind_readable("QuantumDrive"),
            time: "20:44:52".into(),
            watch_title: None,
        },
    ] {
        rows.push(row, overlay::DEFAULT_ROWS);
    }
    // The lines of the running contracts as the log reader makes them: the title, then what the catalog says.
    let contract = |title: &str, tail: String| ContractLine {
        title: title.into(),
        contract: None,
        text: Message::Plain(tf("ov_a_zeile_mit", &[("0", Arg::from(title)), ("1", Arg::from(tail))])),
        goals: Vec::new(),
        steps: None,
        grey: false,
        count: 1,
        complete: false,
        bounty: None,
    };
    let contracts = vec![
        contract(
            "Retake the Outpost",
            tf("auftrag_fehlt", &[("0", Arg::from(2)), ("1", Arg::from(3)), ("2", Arg::from("Morozov-SH Helmet"))]),
        ),
        contract("Protect Fuel Tanks", tf("auftrag_komplett", &[("0", Arg::from(4)), ("1", Arg::from(4))])),
        contract(
            "Clear the Mining Claim",
            tf("auftrag_fehlt", &[("0", Arg::from(1)), ("1", Arg::from(2)), ("2", Arg::from("Arclight Pistol"))]),
        ),
        contract("Deliver Medical Supplies", tf("auftrag_komplett", &[("0", Arg::from(1)), ("1", Arg::from(1))])),
    ];
    let status = Message::Phrase(Phrase::new("ov_status").with("0", 486).with("1", "20:44:52"));
    let extras = website_extras();
    let width = DEFAULT_WIDTH as f32;
    let picture = DASHBOARD_PICTURE.load(std::sync::atomic::Ordering::Relaxed);
    let (kind, as_rows) = (picture % 10, picture >= 10);
    let board_shown = tab == Pane::Dashboard;
    let height = if compass {
        HEIGHT + 232.0
    } else if board_shown {
        HEIGHT + 30.0
    } else {
        HEIGHT
    };
    let height = if kind >= 2 {
        220.0
    } else if kind == 1 {
        height + 40.0
    } else {
        height
    };
    let size = vec2(width + 2.0 * MARGIN, height + 2.0 * MARGIN);
    // A tile as the overlay reads it: the value written short, the ring in the colour of its level or its scale.
    let tile = |key: &str, value: f64| {
        let entry = catalog::entry(key).expect("value of the catalogue");
        let reading = Reading::Number(value);
        overlay::DashTile {
            icon: catalog::icon(entry),
            name: entry.name(),
            value: catalog::short_in(versekit_core::language::current(), entry, &reading),
            gauge: look::gauge(entry, &reading, &Limits::default()),
            lamps: None,
            whole: None,
            row: None,
            text: false,
        }
    };
    let amount = if english { "1.28M" } else { "1,28M" };
    let balance = overlay::DashTile {
        icon: "wallet",
        name: t("tm_w_konto"),
        value: amount.into(),
        gauge: None,
        lamps: None,
        whole: None,
        row: None,
        text: false,
    };
    let mut tiles = vec![tile("gesundheit", 0.86), tile("durst", 0.18), tile("hunger", 0.58), tile("sauerstoff", 0.94)];
    if compass {
        tiles.extend([tile("puls", 92.0), tile("schilde", 0.74), tile("druck", 1.0), tile("schwerkraft", 0.3)]);
        tiles.extend([tile("koerpertemperatur", 36.8), tile("aussentemperatur", -60.0), tile("kompass", 332.1)]);
    }
    tiles.push(balance);
    let board = overlay::Dashboard {
        presets: vec![(0, t("tm_preset_generell")), (1, t("tm_preset_flug"))],
        chosen: 0,
        tiles,
        waiting: None,
        names: kind == 0,
        rows: as_rows,
    };
    let mut alarms = vec![overlay::Alarm {
        icon: "glass-water",
        text: tf("ov_warn_durst", &[("0", Arg::from("18 %"))]),
        severe: false,
    }];
    let helmet = HELMET_PICTURE.load(std::sync::atomic::Ordering::Relaxed);
    if helmet {
        let text = versekit_core::helmet::text_in(versekit_core::language::current());
        alarms.push(overlay::Alarm { icon: versekit_core::helmet::ICON, text, severe: false });
    }
    let lines = overlay::TelemetryLines { balance: None, balance_log: None, earned: None, alarms };
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(SCALE)
        .with_max_steps(50)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui(move |ui| {
            if !installed {
                versekit_ui::install(ui.ctx());
                installed = true;
                ui.ctx().request_repaint();
                return;
            }
            ui.painter().rect_filled(ui.max_rect(), 0.0, egui::Color32::from_rgb(0x0a, 0x10, 0x1c));
            let view = View {
                scheme,
                shown: Shown::Open,
                rows: &rows,
                contracts: &contracts,
                contracts_max: 10,
                behind: Default::default(),
                bounty_line: true,
                report_line: None,
                channel: None,
                hidden: None,
                refinery: &[],
                bank: &[],
                launcher: true,
                status: &status,
                location: None,
                shard: Some("euw1b"),
                shard_hint: None,
                signature: None,
                demand: None,
                update: None,
                update_days: None,
                zone: None,
                game: true,
                locked: false,
                bar: BarSide::Bottom,
                anchored: (true, false),
                opacity: 1.0,
                extras: &extras,
                menu: true,
                drag_under_buttons: false,
                hangar: None,
                hints_outside: false,
                cooldowns: &[],
                parts: overlay::Parts::only(tab),
                tabs: Some(&WEBSITE_TABS),
                tab,
                dashboard: board_shown.then_some(&board),
                telemetry: board_shown.then_some(&lines),
                compass: compass.then_some(332.1),
                compass_inside: compass,
            };
            let at = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(width, height));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at));
            child.set_clip_rect(at);
            if kind >= 2 {
                overlay::show_alone(&mut child, &view, Pane::Dashboard);
            } else {
                show_with_tabs(&mut child, &view);
            }
        });
    harness.run_steps(12);
    if kind == 3 {
        harness.hover_at(pos2(MARGIN + width / 2.0, MARGIN + height / 2.0));
    } else {
        harness.remove_cursor();
    }
    harness.run_steps(3);
    let image = (0..5)
        .find_map(|_| {
            harness.render().ok().or_else(|| {
                std::thread::sleep(std::time::Duration::from_millis(800));
                None
            })
        })
        .expect("render");
    let name = match () {
        () if helmet => "pruefbild-overlay-helm",
        () if compass => "telemetrie-overlay",
        () if board_shown => "screenshot-overlay-dashboard",
        () => "screenshot-overlay",
    };
    let file = format!("{dir}/{name}{}.png", if english { "-en" } else { "" });
    let file = match kind {
        0 => file,
        _ => format!(
            "{dir}/dashboard-{}{}{}.png",
            if as_rows { "zeilen" } else { "ringe" },
            ["", "", "-herausgezogen", "-herausgezogen-zeiger"][kind as usize],
            if english { "-en" } else { "" }
        ),
    };
    image.save(&file).expect("Bild speichern");
    println!("gespeichert: {file}");
}

/// A check picture of an update that has waited three days: the overlay with the game closed (the button can be
/// used) and with the game running (grey), and the bar of the main window above every page (usable, and grey in the
/// game). Marked across the top as a check picture with made-up versions.
fn update_waiting_picture(dir: &str, english: bool) {
    use versekit_core::language::{Arg, t, tf};
    use versekit_core::overlay::{BarSide, DEFAULT_WIDTH, Message, Rows, Shown};
    use versekit_ui::overlay::{self, View};
    use versekit_ui::settings::{UpdateTexts, update_bar};
    const MARGIN: f32 = 12.0;
    const OVERLAY_HEIGHT: f32 = 150.0;
    const BAR_WIDTH: f32 = 760.0;
    let scheme = versekit_core::theme::current();
    let rows = Rows::default();
    let status = Message::Plain(t("ov_spiel_aus"));
    let playing = Message::Plain(t("ov_spiel_an"));
    let days = versekit_core::auto_update::days_text(3);
    let message = tf("s_ul_wartet", &[("version", Arg::from("5.3.0")), ("tage", Arg::from(days))]);
    let (update_word, news_word, blocked) = (t("s_ul_jetzt"), t("was_ist_neu"), t("ov_update_nach_spiel"));
    let width = DEFAULT_WIDTH as f32;
    let size = vec2(MARGIN * 3.0 + width * 2.0, 28.0 + OVERLAY_HEIGHT + 2.0 * 70.0 + 4.0 * MARGIN);
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(SCALE)
        .with_max_steps(50)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui(move |ui| {
            if !installed {
                versekit_ui::install(ui.ctx());
                installed = true;
                ui.ctx().request_repaint();
                return;
            }
            ui.painter().rect_filled(ui.max_rect(), 0.0, egui::Color32::from_rgb(0x0a, 0x10, 0x1c));
            // The mark of a check picture across the top.
            let stripe = Rect::from_min_size(pos2(0.0, 0.0), vec2(size.x, 22.0));
            ui.painter().rect_filled(stripe, 0.0, egui::Color32::from_rgb(0xb0, 0x10, 0x10));
            ui.painter().text(
                stripe.center(),
                egui::Align2::CENTER_CENTER,
                "PRÜFBILD · erfundene Versionen (5.3.0 wartet seit 3 Tagen), nicht live",
                egui::FontId::proportional(13.0),
                egui::Color32::WHITE,
            );
            for (column, game) in [(0.0, false), (1.0, true)] {
                let view = View {
                    scheme,
                    shown: Shown::Open,
                    rows: &rows,
                    contracts: &[],
                    contracts_max: 10,
                    behind: Default::default(),
                    bounty_line: true,
                    report_line: None,
                    channel: None,
                    hidden: None,
                    refinery: &[],
                    bank: &[],
                    launcher: true,
                    status: if game { &playing } else { &status },
                    location: None,
                    shard: None,
                    shard_hint: None,
                    signature: None,
                    demand: None,
                    update: Some("5.3.0"),
                    update_days: Some(3),
                    zone: None,
                    game,
                    locked: false,
                    bar: BarSide::Top,
                    anchored: (false, false),
                    opacity: 1.0,
                    extras: &[],
                    menu: true,
                    drag_under_buttons: false,
                    hangar: None,
                    hints_outside: false,
                    cooldowns: &[],
                    parts: versekit_ui::overlay::Parts::CLASSIC,
                    tabs: None,
                    tab: versekit_ui::overlay::Pane::Blueprints,
                    dashboard: None,
                    telemetry: None,
                    compass: None,
                    compass_inside: false,
                };
                let at = Rect::from_min_size(
                    pos2(MARGIN + column * (width + MARGIN), 28.0 + MARGIN),
                    vec2(width, OVERLAY_HEIGHT),
                );
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at));
                child.set_clip_rect(at);
                overlay::show(&mut child, &view);
            }
            for (row, grey) in [(0.0, false), (1.0, true)] {
                let texts = UpdateTexts {
                    message: &message,
                    update: &update_word,
                    news: &news_word,
                    update_blocked: grey.then_some(blocked.as_str()),
                    urgent: true,
                };
                let at = Rect::from_min_size(
                    pos2(MARGIN, 28.0 + OVERLAY_HEIGHT + 2.0 * MARGIN + row * 70.0),
                    vec2(BAR_WIDTH, 60.0),
                );
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at));
                child.painter().rect_filled(at.expand(4.0), 0.0, egui::Color32::from_rgb(0x12, 0x18, 0x24));
                update_bar(&mut child, scheme, &texts);
            }
        });
    harness.run_steps(12);
    // The pointer over the grey button of the bar in the game: its hint says why.
    let grey = harness
        .query_all_by_role_and_label(Role::Button, &t("s_ul_jetzt"))
        .map(|n| n.rect())
        .max_by(|a, b| a.min.y.total_cmp(&b.min.y));
    if let Some(grey) = grey {
        harness.hover_at(grey.center());
        harness.run_steps(40);
    }
    let image = (0..5)
        .find_map(|_| {
            harness.render().ok().or_else(|| {
                std::thread::sleep(std::time::Duration::from_millis(800));
                None
            })
        })
        .expect("render");
    let file = format!("{dir}/PRUEFBILD-update-wartet{}.png", if english { "-en" } else { "-de" });
    image.save(&file).expect("Bild speichern");
    println!("gespeichert: {file}");
}

/// A check picture of the running contracts on a small screen: 1366 × 768 pixels with the task bar below, the
/// largest text that screen allows, two contracts (one with every blueprint had, one with one missing) and three
/// finds. The overlay starts in its default size in the upper left corner and grows as the program lets it
/// ([`versekit_core::overlay::grown`]), as far as the work area goes. Marked across the top as a check picture.
fn contracts_picture(dir: &str, english: bool, all_open: bool) {
    use versekit_core::blueprints::kind_readable;
    use versekit_core::language::{Arg, Phrase, tf};
    use versekit_core::live_contracts::Line as ContractLine;
    use versekit_core::overlay::{BarSide, Corner, Layout, Message, Row, Rows, Shown, grown};
    use versekit_ui::overlay::{self, View};
    // The screen in pixels, the largest text it allows (the zoom of the overlay) and the task bar.
    const SCREEN: (f32, f32) = (1366.0, 768.0);
    const TASK_BAR: f32 = 40.0;
    const STRIPE: f32 = 22.0;
    let points = versekit_core::font_size::max_points_for_screen(SCREEN.0, SCREEN.1);
    let zoom = versekit_core::font_size::zoom_factor(points);
    let scheme = versekit_core::theme::current();
    let mut rows = Rows::default();
    for (name, kind, code, time) in [
        ("Arclight Pistol", "WeaponPersonal", "S1", "20:12:33"),
        ("Pembroke Helmet", "Char_Armor_Helmet", "S2", "20:41:07"),
        ("Morozov-SH Core", "Char_Armor_Torso", "S2", "20:44:52"),
    ] {
        let row = Row::Found {
            name: name.into(),
            kind: kind_readable(kind),
            code: code.into(),
            time: time.into(),
            caught_up: false,
        };
        rows.push(row, overlay::DEFAULT_ROWS);
    }
    let goals = |names: &[&str]| names.iter().map(|g| (*g).to_string()).collect::<Vec<_>>();
    let contracts = vec![
        ContractLine {
            title: "Protect Fuel Tanks".into(),
            contract: None,
            text: Message::Plain(tf(
                "ov_a_zeile_mit",
                &[
                    ("0", Arg::from("Protect Fuel Tanks")),
                    ("1", Arg::from(tf("auftrag_komplett", &[("0", Arg::from(3)), ("1", Arg::from(3))]))),
                ],
            )),
            goals: goals(&["Barge-Inverter abholen", "Barge-Inverter zu Port Tressler bringen", "Wachen ausschalten"]),
            steps: None,
            grey: false,
            count: 1,
            // With `all_open` both lines keep their objectives: the window has to grow.
            complete: !all_open,
            bounty: None,
        },
        ContractLine {
            title: "Retake the Outpost".into(),
            contract: None,
            text: Message::Plain(tf(
                "ov_a_zeile_mit",
                &[
                    ("0", Arg::from("Retake the Outpost")),
                    (
                        "1",
                        Arg::from(tf(
                            "auftrag_fehlt",
                            &[("0", Arg::from(2)), ("1", Arg::from(3)), ("2", Arg::from("Morozov-SH Helmet"))],
                        )),
                    ),
                ],
            )),
            goals: goals(&["Zum Außenposten fliegen", "Angreifer ausschalten", "Funkturm reparieren"]),
            steps: None,
            grey: false,
            count: 1,
            complete: false,
            bounty: None,
        },
    ];
    let status = Message::Phrase(Phrase::new("ov_status").with("0", 442).with("1", "20:44:52"));
    // In points of the zoomed overlay: the screen, the work area, the place the player chose.
    let size = vec2(SCREEN.0 / zoom, SCREEN.1 / zoom);
    let to_px = |v: f32| (v * zoom).round() as i32;
    let work = versekit_core::overlay::Rect::new(0, 0, SCREEN.0 as i32, (SCREEN.1 - TASK_BAR) as i32);
    let layout = Layout { corner: Corner::TopLeft, bar: BarSide::Top };
    let mut grow = 0i32;
    let mut base = None;
    let mut installed = false;
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(zoom)
        .with_max_steps(80)
        .with_accessibility_check(false)
        .wgpu()
        .build_ui(move |ui| {
            if !installed {
                versekit_ui::install(ui.ctx());
                installed = true;
                ui.ctx().request_repaint();
                return;
            }
            // The whole picture is the screen: the ground goes under the margins of the frame too.
            let screen = ui.ctx().viewport_rect();
            let painter = ui.painter().with_clip_rect(screen);
            painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(0x0a, 0x10, 0x1c));
            let bar = Rect::from_min_max(pos2(0.0, size.y - TASK_BAR / zoom), size.to_pos2());
            painter.rect_filled(bar, 0.0, egui::Color32::from_rgb(0x20, 0x24, 0x2c));
            // The place the player chose: the default size of this text, under the mark of the check picture.
            let chosen = *base.get_or_insert_with(|| {
                let default = overlay::default_size(ui);
                let (x, y) = (versekit_core::overlay::EDGE, to_px(STRIPE / zoom) + versekit_core::overlay::EDGE);
                versekit_core::overlay::Rect::new(x, y, to_px(default.x), to_px(default.y))
            });
            let window = grown(layout, chosen, grow, work);
            let view = View {
                scheme,
                shown: Shown::Open,
                rows: &rows,
                contracts: &contracts,
                contracts_max: 10,
                behind: Default::default(),
                bounty_line: true,
                report_line: None,
                channel: None,
                hidden: None,
                refinery: &[],
                bank: &[],
                launcher: true,
                status: &status,
                location: None,
                shard: Some("euw1b"),
                shard_hint: None,
                signature: None,
                demand: None,
                update: None,
                update_days: None,
                zone: None,
                game: true,
                locked: false,
                bar: BarSide::Top,
                anchored: layout.anchored(),
                opacity: 1.0,
                extras: &[],
                menu: true,
                drag_under_buttons: false,
                hangar: None,
                hints_outside: false,
                cooldowns: &[],
                parts: versekit_ui::overlay::Parts::CLASSIC,
                tabs: None,
                tab: versekit_ui::overlay::Pane::Blueprints,
                dashboard: None,
                telemetry: None,
                compass: None,
                compass_inside: false,
            };
            let at = Rect::from_min_size(
                pos2(window.x as f32 / zoom, window.y as f32 / zoom),
                vec2(window.w as f32 / zoom, window.h as f32 / zoom),
            );
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at));
            child.set_clip_rect(at);
            let out = overlay::show(&mut child, &view);
            // As the program does it: the window takes what the contracts lack, up to the edge of the work area.
            if let Some(need) = out.contracts_need {
                let want =
                    (grow + (need * zoom).round() as i32).clamp(0, versekit_core::overlay::growth_room(chosen, work));
                if (want - grow).abs() > 1 {
                    grow = want;
                    ui.ctx().request_repaint();
                }
            }
            let stripe = Rect::from_min_size(pos2(0.0, 0.0), vec2(size.x, STRIPE / zoom));
            ui.painter().rect_filled(stripe, 0.0, egui::Color32::from_rgb(0xb0, 0x10, 0x10));
            ui.painter().text(
                stripe.center(),
                egui::Align2::CENTER_CENTER,
                format!(
                    "PRÜFBILD NACHHER · 1366×768, Schrift {points} (größte für diesen Bildschirm), erfundene Aufträge"
                ),
                egui::FontId::proportional(12.0 / zoom),
                egui::Color32::WHITE,
            );
        });
    harness.run_steps(40);
    harness.remove_cursor();
    harness.run_steps(3);
    let image = (0..5)
        .find_map(|_| {
            harness.render().ok().or_else(|| {
                std::thread::sleep(std::time::Duration::from_millis(800));
                None
            })
        })
        .expect("render");
    let kind = if all_open { "-aufgeklappt" } else { "" };
    let file = format!("{dir}/PRUEFBILD-auftraege-1366{kind}{}.png", if english { "-en" } else { "-de" });
    image.save(&file).expect("Bild speichern");
    println!("gespeichert: {file}");
}

/// The two pictures of the report page: a report being written (`screenshot-meldung.png`) and the own reports with a
/// conversation (`screenshot-meine-meldungen.png`), `-en` in English. Every name, number and sentence is made up.
fn report_pictures(dir: &str, english: bool) {
    use versekit_core::my_reports::{Entry, Message, Talk};
    use versekit_core::report_public::Kind;
    let say = |de: &str, en: &str| if english { en } else { de }.to_string();
    let entry = |number: &str, title: String, date: &str, public: bool| Entry {
        number: number.to_string(),
        title,
        date: date.to_string(),
        sent: true,
        public,
        ..Entry::default()
    };
    for (name, tab) in [("meldung", 0), ("meine-meldungen", 1)] {
        let (folder, paths) = throwaway(false);
        let mut page = SamplePage::preview_still();
        let state = page.report_page(paths, versekit_core::edition::VERSION);
        state.came_from("hf_bergbau");
        let opened = "VK-7H2KQ9M4TX";
        let text = say(
            "Beim Scannen bleibt die Liste leer, obwohl der Stein erkannt wird.",
            "The list stays empty while scanning, although the rock is recognised.",
        );
        let mut first = entry(
            opened,
            format!("{} (5.14.0)", say("Scanner zeigt keine Werte", "Scanner shows no values")),
            "2026-12-28",
            true,
        );
        first.text.clone_from(&text);
        first.url = Some("https://github.com/Xharig/VerseKit/issues/1".to_string());
        first.working = true;
        first.seen = 2;
        first.answers = 2;
        let mut second = entry(
            "VK-3D8WN5R1CE",
            format!("{} (5.13.2)", say("Route mit zwei Zwischenstopps", "Route with two stops")),
            "2026-12-21",
            false,
        );
        second.seen = 0;
        second.answers = 1;
        let mut third = entry(
            "VK-9PF4BZ6J2A",
            format!("{} (5.13.0)", say("Tippfehler im Lager", "Typo in the storage")),
            "2026-12-12",
            true,
        );
        third.closed = true;
        let message = |developer: bool, at: &str, de: &str, en: &str| Message {
            from_developer: developer,
            at: at.to_string(),
            text: say(de, en),
        };
        let talk = Talk {
            number: opened.to_string(),
            known: true,
            public: true,
            working: true,
            url: first.url.clone(),
            messages: vec![
                message(
                    true,
                    "2026-12-28T18:12:00Z",
                    "Danke für die Meldung. Welche Auflösung hat dein Spiel?",
                    "Thank you for the report. Which resolution does your game run at?",
                ),
                message(false, "2026-12-28T19:40:00Z", "3440 × 1440 im Fenstermodus.", "3440 × 1440, windowed."),
                message(
                    true,
                    "2026-12-29T09:05:00Z",
                    "Gefunden. Die Korrektur kommt mit der nächsten Version.",
                    "Found it. The fix comes with the next version.",
                ),
            ],
            others: 2,
            ..Talk::default()
        };
        let report = format!(
            "VerseKit {}\n\n## {}\n{}\n\n## {}\n{}\n",
            versekit_core::edition::VERSION,
            say("System", "System"),
            "Windows 11 · 2560 × 1440",
            say("Spiel", "Game"),
            say("Game.log gefunden, Sprache Deutsch", "Game.log found, language English"),
        );
        state.preview(vec![first, second, third], vec![talk], Some(opened), "Windows 11", &report);
        state.show_tab(tab);
        state.set_kind(Kind::Bug);
        state.set_reporter("Xharig");
        state.set_title(&say("Scanner zeigt keine Werte", "Scanner shows no values"));
        state.set_message(&text);
        page_picture(dir, english, name, Some("hf_diagnose"), page);
        drop(folder);
    }
}

fn main() {
    // `--en` draws in English; the other words are the folder, the scheme, the kind of pictures, a search word.
    let mut words: Vec<String> = std::env::args().skip(1).collect();
    let english = words.iter().any(|w| w == "--en");
    // `--markt=<folder>`: where `echt` copies the price lists of the market from (public data, read only).
    let market = words.iter().find_map(|w| w.strip_prefix("--markt=")).map(std::path::PathBuf::from);
    // `--p4k=<Data.p4k>`: the archive of the game for the pictures that need action names (read only).
    let archive = words.iter().find_map(|w| w.strip_prefix("--p4k=")).map(std::path::PathBuf::from);
    words.retain(|w| w != "--en" && w != "--de" && !w.starts_with("--markt=") && !w.starts_with("--p4k="));
    let arg = |n: usize| words.get(n - 1).cloned();
    let dir = arg(1).expect("Zielordner");
    let scheme = arg(2).unwrap_or_else(|| "krt".into());
    let what = arg(3).unwrap_or_else(|| "alle".into());
    let all = what == "alle";
    versekit_core::language::set_language(if english {
        versekit_core::language::Choice::En
    } else {
        versekit_core::language::Choice::De
    });
    versekit_core::theme::set_current(&scheme);

    // The real setup assistant, step by step: the full one for a new program, the short one for a program set
    // up with 4.12.
    if what == "einrichtung" || what == "willkommen" {
        assistant_steps(dir, &scheme, what == "willkommen", english);
        return;
    }

    if what == "meldungen" {
        report_pictures(&dir, english);
        return;
    }

    if what == "galerie" {
        gallery_pictures(&dir, english);
        return;
    }

    if what == "freigabe" {
        permission_bar_picture(&dir, english);
        return;
    }

    if what == "webseite" {
        website_pictures(&dir, english, arg(4).as_deref());
        return;
    }

    if what == "telemetrie" {
        telemetry_pictures(&dir, english);
        return;
    }

    if what == "koerper" {
        body_pictures(&dir, english);
        return;
    }

    if what == "verbunden" {
        connected_pictures(&dir, english, arg(4).as_deref());
        return;
    }

    if what == "notiz-markdown" {
        page_picture(&dir, english, "notiz-markdown", Some("hf_notizen"), SamplePage::preview_still());
        return;
    }

    if what == "farbschemata" {
        scheme_pictures(&dir, english);
        return;
    }

    if what == "echt" {
        real_pictures(&dir, english, arg(4).as_deref(), market.as_deref(), archive.as_deref());
        return;
    }

    if what == "signatur" {
        signature_picture(&dir, english, market.as_deref());
        return;
    }

    if what == "pruefung" {
        review_pictures(&dir);
        return;
    }

    if what == "auftraege" {
        contracts_picture(&dir, english, false);
        contracts_picture(&dir, english, true);
        return;
    }

    if what == "overlay" {
        overlay_picture(&dir, english);
        zone_picture(&dir, english);
        return;
    }

    // The page "Kartellbank" in the window model, with the made-up bank of the sample page.
    if what == "kartellbank" {
        website_pictures(&dir, english, Some("kartellbank"));
        return;
    }

    if what == "helm" {
        HELMET_PICTURE.store(true, std::sync::atomic::Ordering::Relaxed);
        overlay_picture_as(&dir, english, versekit_ui::overlay::Pane::Dashboard, false);
        return;
    }

    if what == "dashboardansicht" {
        for picture in [1, 2, 3, 11, 12, 13] {
            DASHBOARD_PICTURE.store(picture, std::sync::atomic::Ordering::Relaxed);
            overlay_picture_as(&dir, english, versekit_ui::overlay::Pane::Dashboard, false);
        }
        return;
    }

    if what == "kompass" {
        overlay_picture_as(&dir, english, versekit_ui::overlay::Pane::Dashboard, true);
        return;
    }

    if what == "updatewartet" {
        update_waiting_picture(&dir, english);
        return;
    }

    if what == "uebersichtsreiter" {
        overview_tabs_pictures(&dir, english);
        return;
    }

    if what == "wikelo" {
        // The tabs of the page Wikelo and its card on the overview, `pruefbild-wikelo-<name>[-en].png`.
        let end = if english { "-en" } else { "" };
        for (name, tab, pinned) in [("angebote", 0, false), ("neu", 1, false), ("bedarf", 2, false), ("karte", 0, true)]
        {
            let mut page = SamplePage::preview_still();
            page.show_wikelo(tab, pinned);
            let mut s =
                Shots { dir: dir.clone(), harness: harness(page, vec2(1226.0, if pinned { 1900.0 } else { 900.0 })) };
            s.steps(12);
            s.snap(&format!("pruefbild-wikelo-{name}{end}"), None);
        }
        return;
    }

    if what == "gutgruen" {
        good_green_picture(&dir, english);
        return;
    }

    if what == "assistent" {
        // The wizard lives in the catalog of the full sample page.
        let mut s = Shots { dir, harness: harness(SamplePage::new(), vec2(1300.0, 2400.0)) };
        s.steps(6);
        let head = s.first_text(WIZARD);
        let card = Rect::from_min_size(pos2(0.0, head.min.y - 8.0), vec2(1300.0, 200.0));
        s.snap("x_assistent_1_start", Some(card));
        let confirm = s.first_named("Bestätigen");
        s.click(confirm.center());
        s.snap("x_assistent_2_bestaetigt", Some(card));
        // Jump to "Fertig" with steps still open.
        let done = s.first_named("Fertig");
        s.click(done.center());
        s.snap("x_assistent_3_fertig_gesperrt", Some(card));
        return;
    }

    let mut s = Shots { dir, harness: harness(SamplePage::preview(), WINDOW) };
    s.steps(6);
    if what == "seite" {
        let word = arg(4).expect("Suchwort");
        s.filter(&word);
        // The first hit below the field.
        let field = s.filter_field();
        let hit = s
            .harness
            .query_all_by_role(Role::Label)
            .filter(|n| n.rect().min.y > field.max.y && n.rect().max.x < field.max.x + 40.0)
            .filter(|n| n.value().is_some_and(|v| v.to_lowercase().contains(&word.to_lowercase())))
            .map(|n| n.rect())
            .min_by(|a, b| a.min.y.total_cmp(&b.min.y))
            .expect("kein Treffer");
        s.click(hit.center());
        s.steps(8);
        s.snap(&format!("z_seite_{word}"), None);
    }
    if all || what == "uebersicht" {
        s.snap(&format!("1_uebersicht_{scheme}"), None);
    }
    if all || what == "kachel" {
        // Hold the "Mein Lager" tile over the "Bauplan-Katalog" tile.
        let from = s.first_text("Mein Lager").center();
        let to = s.first_text("Bauplan-Katalog").center();
        s.hold_and_move(from, to);
        s.snap(&format!("2_kachel_ziehen_{scheme}"), None);
        s.release(to);
    }
    if all || what == "gruppen" {
        // Fold the first two groups so more show, then drag the fourth one up.
        let heads = s.named(GROUP_HEAD);
        s.click(heads[0].center());
        let heads = s.named(GROUP_HEAD);
        s.click(heads[1].center());
        let heads = s.named(GROUP_HEAD);
        let from = heads[3].center();
        let to = pos2(from.x, heads[0].min.y + 2.0);
        s.hold_and_move(from, to);
        s.snap(&format!("3_gruppe_ziehen_{scheme}"), None);
        s.release(to);
        s.snap(&format!("3b_gruppe_oben_{scheme}"), None);
    }
    if all || what == "filter" {
        s.filter("overlay");
        s.snap(&format!("4_menue_filter_{scheme}"), None);
        // Open the hit "Overlay › Wo das Overlay sitzt", scroll the page so
        // the whole screen model shows.
        let hit = s.first_text("Overlay › Wo das Overlay sitzt");
        s.click(hit.center());
        s.steps(4);
        s.hover(pos2(WINDOW.x * 0.65, WINDOW.y * 0.6));
        s.harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -110.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        s.steps(8);
        s.snap(&format!("5_overlay_platz_{scheme}"), None);
    }
}

#[cfg(test)]
mod website_tests {
    /// Without the data of the game a page says so: the run ends with the line and the picture that is there stays.
    /// With the files of the made-up installation the same page is drawn and saved. In both languages.
    #[test]
    fn a_page_without_the_data_of_the_game_keeps_the_picture_that_is_there() {
        use super::{SETTINGS_OF_4_12, SamplePage};
        use versekit_core::language::{Choice, set_language};
        const OLD: &[u8] = b"the picture from before";
        const PROFILE: &str = "StarCitizen/LIVE/USER/Client/0/Profiles/default";
        let _one = super::install::one_at_a_time();
        for (choice, english) in [(Choice::De, false), (Choice::En, true)] {
            set_language(choice);
            let dir = std::env::temp_dir().join(format!("versekit-no-data-{english}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).expect("folder of the pictures");
            let folder = dir.to_string_lossy().into_owned();
            let end = if english { "-en" } else { "" };
            // Ends the run with the line of the empty page and leaves the old picture as it is.
            let stops = |name: &str, run: &dyn Fn()| {
                let file = dir.join(format!("screenshot-{name}{end}.png"));
                std::fs::write(&file, OLD).expect("old picture");
                let said = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).expect_err(name);
                let said = said.downcast_ref::<String>().cloned().unwrap_or_default();
                assert!(said.contains("no picture saved"), "{name}: {said}");
                assert_eq!(std::fs::read(&file).expect("picture"), OLD, "{name}: the old picture was written over");
            };
            for (name, key, needed) in
                [("achsen", "hf_achsen", "actionmaps.xml"), ("blickwinkel", "hf_blickwinkel", "attributes.xml")]
            {
                let (tmp, host) = super::install::build(SETTINGS_OF_4_12, None);
                let draw = || {
                    let page = SamplePage::with_settings(versekit_core::paths::Paths::new(host.clone()));
                    super::page_picture(&folder, english, name, Some(key), page);
                };
                draw();
                let drawn = std::fs::read(dir.join(format!("screenshot-{name}{end}.png"))).expect("picture");
                assert!(drawn.starts_with(b"\x89PNG"), "{name}: with the data of the game the picture is saved");
                std::fs::remove_file(tmp.join(PROFILE).join(needed)).expect("file of the game");
                stops(name, &draw);
            }
            // The lists of the market and the game values are not there without `--markt`.
            for name in ["laeden", "herstellung"] {
                stops(name, &|| super::real_pictures(&folder, english, Some(name), None, None));
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
        set_language(Choice::De);
    }

    /// The pictures of the salvage page show what was searched: the loadout of a ship, what a part gives back. It
    /// needs the price lists and game values: `VERSEKIT_BILDER_MARKT` names the folder that holds them (read only).
    #[test]
    #[ignore = "needs VERSEKIT_BILDER_MARKT, a folder with the price lists and game values"]
    fn the_salvage_pictures_show_what_was_searched() {
        use versekit_core::language::{Choice, set_language};
        let market = std::env::var_os("VERSEKIT_BILDER_MARKT").expect("VERSEKIT_BILDER_MARKT");
        let _one = super::install::one_at_a_time();
        for (choice, english) in [(Choice::De, false), (Choice::En, true)] {
            set_language(choice);
            let dir = std::env::temp_dir().join(format!("versekit-salvage-{english}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).expect("folder of the pictures");
            let folder = dir.to_string_lossy().into_owned();
            let end = if english { "-en" } else { "" };
            for name in ["zerlegen", "bergung"] {
                super::real_pictures(&folder, english, Some(name), Some(std::path::Path::new(&market)), None);
                assert!(dir.join(format!("screenshot-{name}{end}.png")).is_file(), "{name}: no picture");
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
        set_language(Choice::De);
    }

    /// A page the window does not show without its condition: the run ends instead of saving the page shown instead.
    #[test]
    #[should_panic(expected = "shows another page")]
    fn a_picture_of_a_page_the_window_does_not_show_ends_the_run() {
        let dir = std::env::temp_dir().join(format!("versekit-wrong-page-picture-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("folder of the pictures");
        super::website_pictures(&dir.to_string_lossy(), false, Some("bedarf"));
    }

    /// Every overlay picture of the website has the row of tabs; drawing one without it fails in `show_with_tabs`.
    #[test]
    fn the_basetool_picture_shows_every_area() {
        let dir = std::env::temp_dir().join(format!("versekit-basetool-picture-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("folder of the pictures");
        super::connected_pictures(&dir.to_string_lossy(), false, Some("basetool"));
    }

    #[test]
    fn the_overlay_pictures_have_their_tabs() {
        let dir = std::env::temp_dir().join(format!("versekit-overlay-pictures-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("folder of the pictures");
        let dir = dir.to_string_lossy().into_owned();
        super::overlay_picture(&dir, false);
        super::zone_picture(&dir, false);
    }
}
