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

use egui::accesskit::Role;
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use versekit_core::injection::extra_rank::ExtraRank;
use versekit_core::jsonio;
use versekit_core::language::{Choice, Lang, set_thread_language, with_language};
use versekit_core::paths::name_key;
use versekit_core::theme;

use super::*;

fn gain(who: &str, high: i64) -> Gain {
    Gain { who: who.into(), kind: "Standing".into(), low: high, high, unknown: false }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

fn finder() -> Finder {
    Finder {
        contracts: vec![
            Contract {
                key: "alpha_title".into(),
                title: Some("Alpha Run".into()),
                giver: Some("Bit Zeros".into()),
                gains: vec![gain("Bit Zeros", 100)],
                waits: Waits { cooldown: Some((45, 45)), cooldown_spread: Some(10), ..Waits::default() },
                reward: Some(101_000),
                shareable: Some(true),
                region: Some("Stanton".into()),
                systems: names(&["Stanton"]),
                rank: Some(Rank { name: "Contractor".into(), reputation: 2200 }),
                blueprints: Some(names(&["Arclight Pistol", "Beta Legs"])),
                description: Some("Fly to ~mission(Location|Address).".into()),
                ..Contract::default()
            },
            Contract {
                key: "beta_title".into(),
                title: Some("Beta Haul".into()),
                giver: Some("Headhunters".into()),
                gains: vec![gain("Headhunters", 300)],
                waits: Waits { abandoned: Some((1, 1)), ..Waits::default() },
                shareable: Some(false),
                rank: Some(Rank { name: "Neutral".into(), reputation: 0 }),
                blueprints: Some(Vec::new()),
                ..Contract::default()
            },
            Contract { key: "gamma_title".into(), ..Contract::default() },
        ],
        version: "4.10.3-live.1".into(),
        ..Finder::default()
    }
}

fn have(list: &[&str]) -> HashSet<String> {
    list.iter().map(|name| name_key(name)).collect()
}

type State = (ContractFinderState, Option<HashSet<String>>);

fn harness_of(state: ContractFinderState, stock: Option<HashSet<String>>, width: f32) -> Harness<'static, State> {
    let mut harness = Harness::builder()
        .with_size(vec2(width, 2000.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            |ui, (state, stock): &mut State| show_page(ui, theme::current(), state, stock.as_ref()),
            (state, stock),
        );
    harness.run_steps(3);
    harness
}

fn harness(state: ContractFinderState) -> Harness<'static, State> {
    harness_of(state, Some(have(&["Arclight Pistol"])), 1100.0)
}

fn order(harness: &mut Harness<'static, State>) -> Vec<String> {
    let (state, stock) = harness.state_mut();
    state.arranged(stock.as_ref()).into_iter().map(|c| c.key.clone()).collect()
}

/// The cells of a contract: what the data state, "–" where they state nothing, in both languages.
#[test]
fn the_cells_of_a_contract_read_what_the_data_state() {
    set_thread_language(Choice::De);
    let all = finder().contracts;
    assert_eq!(rank_cell(&all[0]), "Contractor");
    assert_eq!(gain_cell(&all[0]), "+100", "the giver's own reputation without its name");
    assert_eq!(reward_cell(&all[0]), "101.000");
    assert_eq!(wait_text(&all[0].waits), ("45 Min".to_string(), None));
    assert_eq!(wait_text(&all[1].waits), ("nach Abbruch".to_string(), Some("1 Min".to_string())));
    assert_eq!(wait_text(&Waits { none: true, ..Waits::default() }), ("keine".to_string(), None));
    for empty in [rank_cell(&all[2]), gain_cell(&all[2]), reward_cell(&all[2]), wait_text(&all[2].waits).0] {
        assert_eq!(empty, "–");
    }
    let other = Contract { giver: Some("X".into()), gains: vec![gain("Rivals", -25)], ..Contract::default() };
    assert_eq!(gain_cell(&other), "Rivals -25", "another party is named");
    let unnamed = Contract { rank: Some(Rank { name: String::new(), reputation: 1000 }), ..Contract::default() };
    assert_eq!(rank_cell(&unnamed), "ab 1.000 Ruf");
    let below = Contract { rank: Some(Rank { name: String::new(), reputation: -5 }), ..Contract::default() };
    assert_eq!(rank_cell(&below), "unter 0 Ruf");
    let gone = Contract { rank_gone: Some(String::new()), ..Contract::default() };
    assert_eq!(rank_cell(&gone), "Rang nicht erreichbar");
    set_thread_language(Choice::En);
    assert_eq!(rank_cell(&unnamed), "from 1,000 reputation");
    assert_eq!(reward_cell(&all[0]), "101,000");
    set_thread_language(Choice::Auto);
}

/// A contract that asks for ranks beside its own names every one in its row, also under the filter by a rank, and
/// large among the facts when it is open; so does it for a condition that could not be read.
#[test]
fn every_extra_rank_shows_in_the_row_and_in_the_open_contract() {
    theme::set_thread_current("krt");
    let rank = |who: &str, rank: &str, reputation| ExtraRank {
        who: who.into(),
        rank: rank.into(),
        reputation,
        ..ExtraRank::default()
    };
    let asked = vec![
        rank("Interstellar Transport Guild", "Sr. Contractor", 2_600),
        rank("Mercenary Guild", "Head Contractor", 5_050),
        rank("United Resource Workers", "Junior", 500),
        ExtraRank { unknown: true, ..ExtraRank::default() },
    ];
    for (lang, label, texts) in [
        (
            Lang::De,
            "Außerdem nötig",
            [
                "Interstellar Transport Guild: Sr. Contractor (2.600 Ruf)",
                "Mercenary Guild: Head Contractor (5.050 Ruf)",
                "United Resource Workers: Junior (500 Ruf)",
                "Weitere Bedingung nötig, VerseKit kennt sie noch nicht",
            ],
        ),
        (
            Lang::En,
            "Also needed",
            [
                "Interstellar Transport Guild: Sr. Contractor (2,600 reputation)",
                "Mercenary Guild: Head Contractor (5,050 reputation)",
                "United Resource Workers: Junior (500 reputation)",
                "Another requirement applies that VerseKit does not know yet",
            ],
        ),
    ] {
        with_language(lang, || {
            let mut with = finder();
            with.contracts[0].also = asked.clone();
            let mut state = ContractFinderState::of(with);
            state.view.rank = Some(Rank { name: "Contractor".into(), reputation: 2200 });
            let mut harness = harness(state);
            for text in texts {
                let row = format!("+ {text}");
                assert!(harness.query_by_label(&row).is_some(), "{text}: the row under the rank filter");
            }
            assert!(harness.query_by_label(label).is_none(), "closed");
            harness.get_by_label("Alpha Run").click();
            harness.run_steps(3);
            assert!(harness.query_by_label(label).is_some(), "the fact");
            assert!(harness.query_by_label(&texts.join("\n")).is_some(), "its values");
        });
    }
}

/// A starter contract carries its mark beside the one of the newest patch, says how many it opens on hover and among
/// the facts, and the box for them alone keeps only those.
#[test]
fn a_starter_contract_is_marked_and_can_be_filtered_for() {
    theme::set_thread_current("krt");
    for (lang, only, fact, many, one) in [
        (
            Lang::De,
            "Nur Startaufträge",
            "Startauftrag",
            "schaltet 7 weitere Aufträge frei",
            "schaltet 1 weiteren Auftrag frei",
        ),
        (Lang::En, "Only starter contracts", "Starter contract", "unlocks 7 more contracts", "unlocks 1 more contract"),
    ] {
        with_language(lang, || {
            for (n, words) in [(7, many), (1, one)] {
                let mut with = finder();
                with.contracts[0].starts = Some(n);
                with.contracts[0].new_in = Some("5.0.0".into());
                let count = with.contracts.len();
                let mut harness = harness(ContractFinderState::of(with));
                assert!(harness.query_by_label("Start").is_some(), "the mark");
                harness.get_by_label("Start").hover();
                // The tooltip waits for the resting pointer.
                harness.run_steps(12);
                assert!(harness.query_by_label(&format!("{fact}: {words}")).is_some(), "{words}: on hover");
                harness.get_by_label("Alpha Run").click();
                harness.run_steps(3);
                assert!(harness.query_by_label(words).is_some(), "{words}: among the facts");
                assert_eq!(order(&mut harness).len(), count);
                harness.get_by_label(only).click();
                harness.run_steps(3);
                assert_eq!(order(&mut harness), [finder().contracts[0].key.clone()]);
                assert!(harness.state().0.is_narrowed());
                harness.state_mut().0.reset();
                assert_eq!(order(&mut harness).len(), count, "the filter is reset with the others");
            }
        });
    }
}

/// The blueprints of a contract count what is owned of all of the system chosen; without a readable collection only how
/// many there are.
#[test]
fn the_blueprint_cell_counts_what_is_owned_and_never_guesses() {
    set_thread_language(Choice::De);
    let contract = Contract {
        blueprints: Some(names(&["A", "B", "C"])),
        by_system: vec![("Nyx".into(), names(&["A", "B"])), ("Stanton".into(), names(&["C"]))],
        ..Contract::default()
    };
    let owned = have(&["A"]);
    assert_eq!(blueprint_cell(&contract, None, Some(&owned)), "1 von 3");
    assert_eq!(blueprint_cell(&contract, Some("Nyx"), Some(&owned)), "1 von 2");
    assert_eq!(blueprint_cell(&contract, Some("Stanton"), Some(&owned)), "0 von 1");
    assert_eq!(blueprint_cell(&contract, None, None), "3 Baupläne");
    assert_eq!(blueprint_cell(&contract, Some("Stanton"), None), "1 Bauplan");
    let none = Contract { blueprints: Some(Vec::new()), ..Contract::default() };
    assert_eq!(blueprint_cell(&none, None, None), "keine");
    assert_eq!(blueprint_cell(&Contract::default(), None, None), "–", "no catalog");
    set_thread_language(Choice::Auto);
}

/// The waits of the page read as the notes VerseKit writes into the contract texts, but for the capitals of yes and
/// no, which the page writes small within a line.
#[test]
fn the_waits_read_as_in_the_contract_texts() {
    let entry = jsonio::loads(
        r#"{"warte": [30, 45], "warte_streuung": 5, "warte_abbruch": 1, "warte_abbruch_streuung": 1,
            "wieder_abbruch": false, "wieder_fehlschlag": true}"#,
    )
    .expect("json");
    let entry = entry.as_object().expect("object");
    for choice in [Choice::De, Choice::En] {
        set_thread_language(choice);
        let noted = terms::lines(entry, &words(), false).join("\n");
        let shown = wait_lines(&Waits::of(entry));
        assert_eq!(shown.len(), 3, "{shown:?}");
        for line in shown {
            let note = format!("# {line}").to_lowercase();
            assert!(noted.to_lowercase().contains(&note), "{line} is not in {noted}");
        }
    }
    set_thread_language(Choice::Auto);
}

/// Every placeholder of a description reads as a word of the language, none as its record name.
#[test]
fn a_description_reads_its_placeholders_as_words() {
    let raw = "Go to ~mission(Location|Address), then ~mission(Destination) and ~mission(Unheard|Of).";
    set_thread_language(Choice::De);
    assert_eq!(description_text(raw), "Go to [Zielort], then [Abgabeort] and [Angabe].");
    set_thread_language(Choice::En);
    assert_eq!(description_text(raw), "Go to [target location], then [drop-off location] and [detail].");
    assert!(names_places(raw) && names_places("~mission(Destination)"));
    assert!(!names_places("~mission(TargetName) and Location"));
    set_thread_language(Choice::Auto);
}

/// The page lists every contract with its giver and values, counts them, filters by a switch and the text and sorts
/// by a click on a head (egui_kittest, no window).
#[test]
fn the_page_lists_filters_and_sorts_the_contracts() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let mut harness = harness(ContractFinderState::of(finder()));
    assert!(harness.query_by_label("Alpha Run").is_some(), "a title");
    assert!(harness.query_by_label("gamma_title").is_some(), "the key where no title is known");
    assert!(harness.query_by_label_contains("Bit Zeros · Stanton · teilbar").is_some(), "the line under it");
    assert!(harness.query_by_label("1 von 2").is_some(), "owned of all");
    assert!(harness.query_by_label("3 von 3 Aufträgen").is_some(), "the count");
    assert!(harness.query_by_label("Stand der Spieldaten: 4.10.3-live.1").is_some());
    assert_eq!(order(&mut harness), ["alpha_title", "beta_title", "gamma_title"], "by title at first");

    // The first click on the reputation starts with the most; the contract without a gain stays last.
    harness.get_by_label("Ruf").click();
    harness.run_steps(2);
    assert_eq!(order(&mut harness), ["beta_title", "alpha_title", "gamma_title"]);
    harness.get_by_label("Ruf").click();
    harness.run_steps(2);
    assert_eq!(order(&mut harness), ["alpha_title", "beta_title", "gamma_title"]);

    // Only contracts with a blueprint: the empty list of Beta is none.
    harness.get_by_role_and_label(Role::CheckBox, "Nur mit Bauplan").click();
    harness.run_steps(2);
    assert!(harness.state().0.view.with_blueprint);
    assert_eq!(order(&mut harness), ["alpha_title"]);
    assert!(harness.query_by_label("1 von 3 Aufträgen").is_some());
    assert!(harness.query_by_label("Beta Haul").is_none(), "a contract filtered out is not drawn");

    assert!(harness.state().0.is_narrowed());
    harness.state_mut().0.reset();
    assert!(!harness.state().0.is_narrowed());
    harness.run_steps(2);
    assert_eq!(order(&mut harness).len(), 3);

    // Only with a missing blueprint follows the collection; once all are owned none is left.
    harness.get_by_role_and_label(Role::CheckBox, "Nur mit fehlendem Bauplan").click();
    harness.run_steps(2);
    assert_eq!(order(&mut harness), ["alpha_title"]);
    harness.state_mut().1 = Some(have(&["Arclight Pistol", "Beta Legs"]));
    harness.run_steps(2);
    assert!(order(&mut harness).is_empty());
    assert!(harness.query_by_label("0 von 3 Aufträgen").is_some());

    harness.state_mut().0.reset();
    harness.run_steps(2);
    let field = harness.get_by_role(Role::TextInput);
    field.click();
    harness.run_steps(1);
    harness.get_by_role(Role::TextInput).type_text("arclight");
    harness.run_steps(2);
    assert_eq!(order(&mut harness), ["alpha_title"]);
    set_thread_language(Choice::Auto);
}

#[test]
fn new_contracts_are_marked_and_can_be_chosen_by_version() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let mut with = finder();
    with.contracts[0].new_in = Some("5.0.0".into());
    with.contracts[1].new_in = Some("4.10.0".into());
    let mut harness = harness(ContractFinderState::of(with));
    let marks = |harness: &Harness<'static, State>| harness.query_all_by_label("Neu").count();
    assert_eq!(marks(&harness), 1, "only the newest version carries the mark");
    assert_eq!(harness.state().0.choices.patches, [("5.0.0".to_string(), 1), ("4.10.0".to_string(), 1)]);

    harness.get_by_role_and_label(Role::ComboBox, "Alle Patches").click();
    harness.run_steps(2);
    harness.get_by_label("Neu in 4.10.0 (1)").click();
    harness.run_steps(2);
    assert_eq!(order(&mut harness), ["beta_title"]);
    assert!(harness.query_by_label("1 von 3 Aufträgen").is_some());
    assert!(harness.state().0.is_narrowed());

    // A list read anew keeps the version while it offers it, else lets it go.
    harness.state_mut().0.keep_filters();
    assert_eq!(harness.state().0.view.patch.as_deref(), Some("4.10.0"));
    harness.state_mut().0.choices.patches.retain(|(version, _)| version != "4.10.0");
    harness.state_mut().0.keep_filters();
    assert_eq!(harness.state().0.view.patch, None);

    harness.state_mut().0.view.patch = Some("5.0.0".into());
    harness.state_mut().0.reset();
    assert_eq!(harness.state().0.view.patch, None);
    set_thread_language(Choice::Auto);
}

#[test]
fn without_new_contracts_there_is_no_drop_down_and_no_mark() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let harness = harness(ContractFinderState::of(finder()));
    assert!(harness.query_by_role_and_label(Role::ComboBox, "Alle Patches").is_none());
    assert!(harness.query_by_label("Neu").is_none());
    assert!(harness.query_by_role_and_label(Role::ComboBox, "Alle Systeme").is_some(), "the others stay");
    set_thread_language(Choice::Auto);
}

/// Without a readable collection the page says how many blueprints there are and offers no filter for missing ones.
#[test]
fn without_a_collection_no_blueprint_is_said_to_be_missing() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let mut harness = harness_of(ContractFinderState::of(finder()), None, 1100.0);
    assert!(harness.query_by_label("2 Baupläne").is_some());
    assert!(harness.query_by_label_contains("0 von 2").is_none());
    harness.get_by_label("Alpha Run").click();
    harness.run_steps(3);
    assert!(harness.query_by_label("Baupläne: 2").is_some());
    set_thread_language(Choice::Auto);
}

/// A click on a title or on the button of the blueprints opens the contract, one at a time; open it tells what to do,
/// the rest of its values and its blueprints.
#[test]
fn a_contract_opens_to_what_it_asks_and_its_blueprints() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let mut harness = harness(ContractFinderState::of(finder()));
    assert!(harness.query_by_label("Was du tun musst").is_none());
    harness.get_by_label("Alpha Run").click();
    harness.run_steps(3);
    assert_eq!(harness.state().0.open(), Some("alpha_title"));
    assert!(harness.query_by_label("Fly to [Zielort].").is_some());
    assert!(harness.query_by_label_contains("erst im angenommenen Auftrag").is_some());
    for fact in ["Belohnung", "101.000 aUEC", "Teilbar", "ja"] {
        assert!(harness.query_by_label(fact).is_some(), "{fact}");
    }
    assert!(harness.query_by_label("Baupläne: 1 von 2").is_some());
    assert!(harness.query_by_label("Arclight Pistol").is_some() && harness.query_by_label("Beta Legs").is_some());

    harness.get_by_label("Beta Haul").click();
    harness.run_steps(3);
    assert_eq!(harness.state().0.open(), Some("beta_title"), "only one stands open");
    assert!(harness.query_by_label("Arclight Pistol").is_none());
    assert!(harness.query_by_label("Keine Beschreibung in den Spieldaten").is_some());
    harness.get_by_label("Beta Haul").click();
    harness.run_steps(3);
    assert_eq!(harness.state().0.open(), None);

    harness.get_by_label("1 von 2").click();
    harness.run_steps(3);
    assert_eq!(harness.state().0.open(), Some("alpha_title"), "the button opens it too");
    // It stays open while the list is sorted anew.
    harness.get_by_label("aUEC").click();
    harness.run_steps(3);
    assert_eq!(harness.state().0.open(), Some("alpha_title"));
    set_thread_language(Choice::Auto);
}

/// An open contract states its facts above what it asks: where to take it, the rank with its reputation larger than
/// the other values, and the region only where it says more than the places of taking.
#[test]
fn the_facts_of_an_open_contract_stand_first_and_the_rank_stands_out() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let shown = |accept: Option<&str>, region: Option<&str>| {
        let mut all = finder();
        all.contracts[0].accept = accept.map(str::to_string);
        all.contracts[0].region = region.map(str::to_string);
        all.contracts[0].rank_max = Some(Rank { name: "Elite Contractor".into(), reputation: 95_250 });
        let mut state = ContractFinderState::of(all);
        state.toggle("alpha_title");
        harness(state)
    };
    let open = shown(Some("Pyro (Bloom)"), Some("Pyro (Bloom, Monox)"));
    // The lowest node of a label: "Wartezeit" also heads a column of the list.
    let top = |label: &str| open.get_all_by_label(label).map(|n| n.rect().top()).fold(0.0, f32::max);
    let asks = top("Was du tun musst");
    let rank = "Contractor (2.200 Ruf) bis Elite Contractor (95.250 Ruf)";
    for label in
        ["Annehmen in", "Weitere Region", "Rang", rank, "Ruf-Gewinn", "Belohnung", "Wartezeit", "Teilbar", "Gegner"]
    {
        assert!(top(label) < asks, "{label} stands above the text");
    }
    assert!(top("Annehmen in") < top("Rang") && top("Rang") < top("Ruf-Gewinn"));
    assert!(open.query_by_label("Monox").is_some(), "what the region holds beyond the places of taking stays");
    assert_eq!(open.get_all_by_label("Bloom").count(), 1, "a place of taking is not named twice");
    assert!(
        open.get_by_label(rank).rect().height() > open.get_by_label("101.000 aUEC").rect().height(),
        "the rank is larger than the other values"
    );
    assert!(open.query_by_label("2.200 Ruf").is_some(), "the list line names the reputation of the rank");

    for region in ["Stanton", "Stanton (Hurston)"] {
        let within = shown(Some("Stanton"), Some(region));
        assert!(within.query_by_label("Annehmen in").is_some(), "{region}");
        assert!(within.query_by_label("Weitere Region").is_none() && within.query_by_label("Region").is_none());
    }
    let unknown = shown(None, Some("Stanton"));
    assert!(unknown.query_by_label("Annehmen in").is_none() && unknown.query_by_label("Region").is_some());
    let nothing = shown(None, None);
    assert!(nothing.query_by_label("Annehmen in").is_none() && nothing.query_by_label("Region").is_none());
    // What the files state nothing of is said so, and yes and no are written small within a line.
    let mut all = finder();
    all.contracts[0].rank = None;
    all.contracts[0].gains.clear();
    all.contracts[0].reward = None;
    all.contracts[0].waits.again_abandoned = Some(true);
    let mut state = ContractFinderState::of(all);
    state.toggle("alpha_title");
    let bare = harness(state);
    assert!(bare.get_all_by_label("keine Angabe").count() >= 3, "rank, reputation gain and payout");
    assert!(bare.query_by_label_contains("nach Abbruch ja").is_some(), "yes is written small");
    set_thread_language(Choice::Auto);
}

/// The rank is chosen after the giver, shows what a holder of it can take, and goes with another giver.
#[test]
fn a_rank_belongs_to_its_giver() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let mut all = finder();
    all.contracts.push(Contract {
        key: "delta_title".into(),
        giver: Some("Bit Zeros".into()),
        rank: Some(Rank { name: "Elite".into(), reputation: 9000 }),
        ..Contract::default()
    });
    let mut harness = harness(ContractFinderState::of(all));
    assert!(harness.query_by_label_contains("Erst Auftraggeber wählen").is_some());
    harness.state_mut().0.choose_giver(Some("Bit Zeros".into()));
    harness.run_steps(2);
    assert!(harness.query_by_label_contains("Mein Rang: egal").is_some());
    assert!(harness.query_by_label("2 von 2 Aufträgen von Bit Zeros").is_some());
    let ranks = harness.state().0.finder.ranks_of("Bit Zeros");
    {
        let state = &mut harness.state_mut().0;
        (state.view.ladder, state.view.rank) = ranks.first().cloned().map_or((None, None), |(l, r)| (l, Some(r)));
        state.rearrange();
    }
    harness.run_steps(2);
    assert_eq!(order(&mut harness), ["alpha_title"], "a Contractor does not take what starts at Elite");
    harness.state_mut().0.choose_giver(Some("Headhunters".into()));
    assert_eq!(harness.state().0.view.rank, None);
    set_thread_language(Choice::Auto);
}

/// A giver with ranks on two scales shows them apart, each under the name of its scale; a giver with one scale has no
/// heading.
#[test]
fn the_ranks_of_two_scales_stand_apart() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let rank = |name: &str, reputation: i64| Rank { name: name.into(), reputation };
    let contract = |key: &str, giver: &str, ladder: &str, rank: Rank| Contract {
        key: key.into(),
        giver: Some(giver.into()),
        ladder: Some(ladder.into()),
        rank: Some(rank),
        ..Contract::default()
    };
    let all = Finder {
        contracts: vec![
            contract("haul_a", "Covalex", "haul", rank("Trainee", 0)),
            contract("haul_b", "Covalex", "haul", rank("Rookie", 200)),
            contract("guard", "Covalex", "faction", rank("Applicant", 0)),
            contract("odd", "Covalex", "nameless", rank("Rank VI", 480_000)),
            contract("single", "Shubin", "faction", rank("Applicant", 0)),
        ],
        ladders: HashMap::from([
            ("haul".to_string(), vec![rank("Trainee", 0), rank("Rookie", 200)]),
            ("faction".to_string(), vec![rank("Applicant", 0), rank("Jr. Contractor", 350)]),
            ("nameless".to_string(), vec![rank("Rank VI", 480_000)]),
        ]),
        ladder_names: HashMap::from([
            ("haul".to_string(), "Hauling".to_string()),
            ("faction".to_string(), "Standing".to_string()),
        ]),
        ..Finder::default()
    };
    let headings = |giver: &str| ladder_headings(&all, giver, &all.ranks_of(giver));
    let covalex = headings("Covalex");
    assert_eq!((covalex[0].start, covalex[0].text.as_str()), (0, "Hauling · Aufträge: 2"), "the most contracts first");
    let mut rest: Vec<&str> = covalex[1..].iter().map(|heading| heading.text.as_str()).collect();
    rest.sort_unstable();
    assert_eq!(rest, ["Standing · Aufträge: 1", "Weitere Ränge · Aufträge: 1"]);
    assert_eq!(headings("Shubin"), [], "one scale needs no heading");

    let mut harness = harness(ContractFinderState::of(all));
    harness.state_mut().0.choose_giver(Some("Covalex".into()));
    harness.run_steps(2);
    harness.get_by_label_contains("Mein Rang: egal").click();
    harness.run_steps(3);
    assert!(harness.query_by_label("Hauling · Aufträge: 2").is_some());
    assert!(harness.query_by_label("Standing · Aufträge: 1").is_some());
    harness.get_by_label("Rookie (200 Ruf)").click();
    harness.run_steps(3);
    assert_eq!(harness.state().0.view.ladder.as_deref(), Some("haul"));
    let closed = harness.get_by_label_contains("Mein Rang: egal").value();
    assert_eq!(closed.as_deref(), Some("Hauling: Rookie (200 Ruf)"), "closed it names the scale");
    set_thread_language(Choice::Auto);
}

/// Whether a text is painted and lies wholly inside the area it is clipped to.
fn in_sight(shapes: &[egui::epaint::ClippedShape], words: &str) -> bool {
    fn of(shape: &egui::Shape, clip: egui::Rect, words: &str) -> bool {
        match shape {
            egui::Shape::Text(text) => {
                text.galley.text() == words && clip.contains_rect(text.galley.rect.translate(text.pos.to_vec2()))
            }
            egui::Shape::Vec(all) => all.iter().any(|shape| of(shape, clip, words)),
            _ => false,
        }
    }
    shapes.iter().any(|clipped| of(&clipped.shape, clipped.clip_rect, words))
}

/// With scales of the usual length the heading of the second one is in sight as the list opens, without scrolling.
#[test]
fn the_heading_of_the_second_scale_is_in_sight_as_the_list_opens() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let ranks =
        |count: i64| (0..count).map(|at| Rank { name: format!("Rank {at}"), reputation: at * 100 }).collect::<Vec<_>>();
    let contract = |key: &str, ladder: &str| Contract {
        key: key.into(),
        giver: Some("Covalex".into()),
        ladder: Some(ladder.into()),
        rank: Some(Rank { name: "Rank 0".into(), reputation: 0 }),
        ..Contract::default()
    };
    let all = Finder {
        contracts: vec![contract("haul_a", "haul"), contract("haul_b", "haul"), contract("guard", "faction")],
        ladders: HashMap::from([("haul".to_string(), ranks(8)), ("faction".to_string(), ranks(6))]),
        ladder_names: HashMap::from([
            ("haul".to_string(), "Hauling".to_string()),
            ("faction".to_string(), "Standing".to_string()),
        ]),
        ..Finder::default()
    };
    let mut harness = harness(ContractFinderState::of(all));
    harness.set_size(vec2(1100.0, 620.0));
    harness.state_mut().0.choose_giver(Some("Covalex".into()));
    harness.run_steps(2);
    harness.get_by_label_contains("Mein Rang: egal").click();
    harness.run_steps(6);
    assert!(in_sight(&harness.output().shapes, "Hauling · Aufträge: 2"));
    assert!(in_sight(&harness.output().shapes, "Standing · Aufträge: 1"), "the second heading needs no scrolling");
    set_thread_language(Choice::Auto);
}

/// The words that the wrapping of the text shapes cut in the middle (a row ends with a letter or digit, the next one
/// begins with one), as `first|second`.
fn cut_words(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    fn of(shape: &egui::epaint::Shape, found: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => {
                for (at, row) in text.galley.rows.iter().enumerate() {
                    let Some(next) = text.galley.rows.get(at + 1) else { continue };
                    let (Some(last), Some(first)) = (row.row.glyphs.last(), next.row.glyphs.first()) else { continue };
                    if !row.ends_with_newline && last.chr.is_alphanumeric() && first.chr.is_alphanumeric() {
                        found.push(format!("{}|{}", row.row.text(), next.row.text()));
                    }
                }
            }
            egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|inner| of(inner, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    shapes.iter().for_each(|clipped| of(&clipped.shape, &mut found));
    found
}

/// Heads and values stand whole at the least width of the page, a contract open or not: no word is broken in the middle
/// in the narrowest window, in both languages, and the least widths of the columns fit into the room of the list.
#[test]
fn no_word_is_broken_in_the_middle_at_the_least_width() {
    theme::set_thread_current("krt");
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let mut state = ContractFinderState::of(finder());
        state.toggle("alpha_title");
        let mut harness = Harness::builder()
            .with_size(vec2(880.0, 900.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, (state, least): &mut (ContractFinderState, Vec<f32>)| {
                    let owned = have(&["Arclight Pistol"]);
                    let places = state.arranged_places(Some(&owned)).to_vec();
                    *least = state.least_widths(ui, &places, Some(&owned));
                    show_page(ui, theme::current(), state, Some(&owned));
                },
                (state, Vec::new()),
            );
        harness.run_steps(4);
        let cut = cut_words(&harness.output().shapes);
        assert!(cut.is_empty(), "{language:?}: {cut:?}");
        let least = harness.state().1.clone();
        assert_eq!(least.len(), COLUMNS.len());
        assert!(least.iter().all(|width| *width > 10.0), "{least:?}");
        // The list is the width of the window less the menu of the real window (about 270) and the margins of the
        // card; the gaps between the columns stand off it.
        let room = 880.0 - 270.0 - (COLUMNS.len() - 1) as f32 * COLUMN_GAP;
        assert!(least.iter().sum::<f32>() <= room, "{language:?}: the least widths {least:?} do not fit into {room}");
    }
    set_thread_language(Choice::Auto);
}

/// The button of the blueprints stands whole in its column, whose width its words and icon set: no frame drawn in a
/// cell reaches past the edge the cell is clipped at.
#[test]
fn the_button_of_the_blueprints_is_not_cut() {
    fn cut(shape: &egui::Shape, clip: egui::Rect, found: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Rect(frame) if frame.rect.left() >= clip.left() && frame.rect.right() > clip.right() + 0.5 => {
                found.push(frame.rect);
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| cut(shape, clip, found)),
            _ => {}
        }
    }
    theme::set_thread_current("krt");
    set_thread_language(Choice::De);
    for width in [880.0, 1270.0] {
        let harness = harness_of(ContractFinderState::of(finder()), Some(have(&["Arclight Pistol"])), width);
        let mut found = Vec::new();
        for clipped in &harness.output().shapes {
            cut(&clipped.shape, clipped.clip_rect, &mut found);
        }
        assert!(found.is_empty(), "{width}: cut frames {found:?}");
    }
    set_thread_language(Choice::Auto);
}

/// How far the titles of two contracts stand apart in a wide window.
fn row_height(first: &str, blueprints: usize) -> f32 {
    let long = |key: &str, title: &str| Contract {
        key: key.into(),
        title: Some(title.into()),
        giver: Some("Citizens for Prosperity".into()),
        gains: vec![gain("Citizens for Prosperity", 25_000)],
        waits: Waits { abandoned: Some((1440, 2880)), ..Waits::default() },
        reward: Some(1_250_000),
        shareable: Some(true),
        systems: names(&["Nyx", "Pyro", "Stanton"]),
        rank: Some(Rank { name: "Senior Contractor Associate".into(), reputation: 2200 }),
        blueprints: Some((0..blueprints).map(|n| format!("Part {n:02}")).collect()),
        ..Contract::default()
    };
    let finder = Finder {
        contracts: vec![long("a", first), long("b", "Zulu: the second contract of this list")],
        ..Finder::default()
    };
    let harness = harness_of(ContractFinderState::of(finder), Some(HashSet::new()), 1270.0);
    harness.get_by_label("Zulu: the second contract of this list").rect().top()
        - harness.get_by_label(first).rect().top()
}

/// A closed contract takes a title line and the line under it, also with the longest values and many blueprints.
#[test]
fn a_closed_contract_takes_two_lines() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let two = row_height("Bereinigung: Geschütztes Gebiet sichern (Priorität)", 28);
    assert!(two < 62.0, "two lines, not {two}");
    let wrapped = row_height(&"Ein sehr langer Titel ".repeat(12), 28);
    assert!(wrapped > two + 10.0, "the check sees a third line: {wrapped} against {two}");
    set_thread_language(Choice::Auto);
}

/// The sorted column keeps room for the arrow of its head, the others do not.
#[test]
fn the_sorted_column_keeps_room_for_its_arrow() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let least_by = |sort: Column| {
        let mut state = ContractFinderState::of(finder());
        state.view.sort = sort;
        let mut harness = Harness::builder()
            .with_size(vec2(880.0, 700.0))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, (state, least): &mut (ContractFinderState, Vec<f32>)| {
                    let places = state.arranged_places(None).to_vec();
                    *least = state.least_widths(ui, &places, None);
                },
                (state, Vec::new()),
            );
        harness.run_steps(2);
        harness.state().1.clone()
    };
    let by_title = least_by(Column::Title);
    let by_gain = least_by(Column::Gain);
    assert!(by_title[0] >= by_gain[0]);
    assert!(by_gain[2] > by_title[2], "the reputation column has the arrow room when sorted");
    // `column_widths` hands the room left over on by the shares, and never gives less than the least.
    let widths = column_widths(1000.0, &by_title);
    assert!(widths.iter().zip(&by_title).all(|(width, least)| width >= least));
    assert!((widths.iter().sum::<f32>() - 1000.0).abs() < 0.5, "{widths:?}");
    let narrow = column_widths(10.0, &by_title);
    assert_eq!(narrow, by_title, "where the room does not suffice every column keeps its least width");
    set_thread_language(Choice::Auto);
}

/// Without data the page says where they come from, and shows no filter.
#[test]
fn without_data_the_page_says_where_they_come_from() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let harness = harness(ContractFinderState::of(Finder::default()));
    assert!(harness.query_by_label("Noch keine Auftragsdaten.").is_some());
    assert!(harness.query_by_role_and_label(Role::CheckBox, "Nur mit Bauplan").is_none());
    set_thread_language(Choice::Auto);
}

/// The preview shows its made-up contracts, nothing read.
#[test]
fn the_preview_has_contracts_of_its_own() {
    let mut state = ContractFinderState::sample();
    state.refresh(100.0);
    assert!(state.contracts().len() >= 3);
    assert!(state.contracts().iter().any(|c| c.title.is_none()), "one shows what unknown looks like");
}

/// An open contract of the preview shows its expected enemies beside the label "Gegner" / "Enemies", in both
/// languages.
#[test]
fn the_preview_shows_the_expected_enemies_of_a_contract() {
    for (choice, word, none) in [(Choice::De, "Gegner", "keine Angabe"), (Choice::En, "Enemies", "not stated")] {
        set_thread_language(choice);
        theme::set_thread_current("krt");
        let mut state = ContractFinderState::sample();
        let key = state.contracts().iter().find(|c| c.enemies.is_some()).map(|c| c.key.clone());
        state.toggle(&key.expect("a contract with enemies"));
        let harness = harness(state);
        assert!(harness.query_by_label(word).is_some(), "no line labelled {word:?}");
        assert!(harness.query_by_label(none).is_none(), "the enemies are stated");
    }
    set_thread_language(Choice::Auto);
}

/// A data folder with a game folder: a payout the game computes (only a base value) with and without an amount in
/// the catalog, a fixed one, and a way to a blueprint with a rank the game gives no name.
fn rewards_folder(tag: &str) -> (std::path::PathBuf, Paths) {
    use versekit_core::paths::{ENV_INSTALL_DIR, Host};
    let dir = std::env::temp_dir().join(format!("versekit-{tag}-{}", versekit_core::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&dir);
    let (home, game) = (dir.join("home"), dir.join("game"));
    let ini = game.join("data").join("Localization").join("english");
    std::fs::create_dir_all(&ini).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(game.join("Game.log"), "").unwrap();
    std::fs::write(
        ini.join("global.ini"),
        "\u{feff}Computed_Title=Computed Run\r\nFixed_Title=Fixed Run\r\nListed_Title=Listed Run\r\n",
    )
    .unwrap();
    let (home_text, game_text) = (home.to_string_lossy().into_owned(), game.to_string_lossy().into_owned());
    let paths = Paths::new(Host::new(
        versekit_core::pypath::Flavor::native(),
        &[
            (versekit_core::envvars::ENV_HOME, home_text.as_str()),
            (versekit_core::envvars::ENV_NO_NET, "1"),
            (ENV_INSTALL_DIR, game_text.as_str()),
        ],
        &home_text,
    ));
    let table = r#"{"format": 8, "version": "5.0.0-live.1", "regionen": {}, "datenfehler": "",
        "auftraege": {"computed_title": [{"wer": "F", "was": "Standing", "wieviel": 100}],
                      "fixed_title": [{"wer": "F", "was": "Standing", "wieviel": 100}],
                      "listed_title": [{"wer": "F", "was": "Standing", "wieviel": 100}]},
        "angaben": {"computed_title": {"belohnung_ca": 34000}, "fixed_title": {"belohnung": 9000},
                    "listed_title": {"belohnung_ca": 5000}}, "angaben_quelle": "spieldaten"}"#;
    let catalog = r#"{"version": "5.0.0-live.1",
        "bauplaene": {"a": {"n": "A", "q": [
            {"auftrag": "Computed Run", "typ": "Delivery", "fraktion": "F", "uec_ca": 34000,
             "rang": "ReputationStanding_Nameless", "rep": 2200},
            {"auftrag": "Fixed Run", "typ": "Delivery", "fraktion": "F", "uec": 9000}]}},
        "missionen": {"Computed_Title": {"bp": ["A"], "uec": 34000}, "Fixed_Title": {"bp": ["A"], "uec": 9000},
                      "Listed_Title": {"bp": ["A"]}}}"#;
    let table_file = paths.app_file(versekit_core::injection::reputation::CACHE_FILE);
    std::fs::create_dir_all(std::path::Path::new(&table_file).parent().unwrap()).unwrap();
    std::fs::write(&table_file, table).unwrap();
    std::fs::write(paths.app_file(versekit_core::catalog_cache::LIST_CACHE_FILE), catalog).unwrap();
    (dir, paths)
}

/// The list of the blueprints of a data folder written by [`rewards_folder`].
fn blueprint_list_of(paths: &Paths) -> versekit_core::catalog_cache::CatalogCache {
    let file = paths.app_file(versekit_core::catalog_cache::LIST_CACHE_FILE);
    versekit_core::catalog_cache::parse(&jsonio::read_json(&file).unwrap())
}

/// Whether a widget shows a text that holds `wanted`.
fn shows(add: impl FnMut(&mut Ui), wanted: &str) -> bool {
    let mut harness = Harness::builder().with_size(vec2(900.0, 500.0)).build_ui(add);
    harness.run();
    harness.query_all_by_label_contains(wanted).next().is_some()
}

#[test]
fn every_display_says_the_same_reward() {
    set_thread_language(Choice::De);
    let lang = language::current();
    let (dir, paths) = rewards_folder("reward");
    assert!(!versekit_core::mission_log::ini_files(&paths).is_empty(), "the language file is found");
    let finder = contract_finder::load(&paths);
    let rewards = versekit_core::contract_rewards::Rewards::load_kept(&paths);
    for (key, title, amount, approx) in [
        ("computed_title", "Computed Run", 34_000, true),
        ("fixed_title", "Fixed Run", 9000, false),
        ("listed_title", "Listed Run", 5000, true),
    ] {
        let contract = finder.contracts.iter().find(|c| c.key == key).unwrap();
        let cell = marked(count(amount), approx);
        assert_eq!(reward_cell(contract), cell, "finder: {title}");
        let booked = rewards.reward_of_title(title).expect(title);
        assert_eq!((booked.amount, booked.approx), (amount, approx), "finances: {title}");
        let mut state = versekit_core::streamdeck::State::default();
        let field = versekit_core::streamdeck::contract_reward_value(Some(booked));
        state.fields.insert(versekit_core::streamdeck::FIELD_CONTRACT_REWARD.into(), field);
        let money = marked(versekit_core::formats::money(lang, amount as f64), approx);
        let deck = versekit_core::streamdeck::contract_reward_text(&state, lang);
        assert_eq!(deck.as_deref(), Some(money.as_str()), "Stream Deck: {title}");
    }
    assert!(marked("1".into(), true).starts_with("ca. "));

    // The blueprint page and the contracts worth doing name the ways with the same texts.
    let list = blueprint_list_of(&paths);
    let best = versekit_core::blueprints::worthwhile_contracts(&list, &Default::default());
    for way in &list.blueprints[0].ways {
        let booked = rewards.reward_of_title(&way.contract).unwrap();
        let money = marked(versekit_core::formats::money(lang, booked.amount as f64), booked.approx);
        assert_eq!(crate::blueprint_list::reward_text(lang, way), Some(money.clone()), "page: {}", way.contract);
        let worth: Vec<_> = best.iter().filter(|b| b.title == way.contract).cloned().collect();
        let scheme = theme::current();
        let listed = |ui: &mut Ui| {
            crate::blueprint_progress::best_contracts(ui, scheme, &worth);
        };
        assert!(shows(listed, &money), "worthwhile: {money}");
    }
    set_thread_language(Choice::Auto);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_rank_without_a_name_is_told_the_same_way_everywhere() {
    set_thread_language(Choice::De);
    let (dir, paths) = rewards_folder("rank");
    let list = blueprint_list_of(&paths);
    let way = list.blueprints[0].ways.iter().find(|w| w.rank.is_some()).unwrap().clone();
    let finder = rank_name(&Rank { name: way.rank.clone().unwrap(), reputation: 2200 });
    assert!(!finder.is_empty() && !finder.contains("ReputationStanding_"), "{finder}");
    let best = versekit_core::blueprints::worthwhile_contracts(&list, &Default::default());
    let worth = best.iter().find(|b| b.title == way.contract).unwrap();
    assert_eq!(worth.rank.as_deref(), Some(finder.as_str()), "worthwhile");
    let scheme = theme::current();
    let below = |ui: &mut Ui| crate::blueprint_list::further_way(ui, scheme, language::current(), &way);
    assert!(shows(below, &finder), "page: {finder}");
    assert!(!shows(below, "ReputationStanding_"));
    set_thread_language(Choice::Auto);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_wait_has_the_same_number_of_days_everywhere() {
    set_thread_language(Choice::De);
    for (minutes, days) in [(2160, "2"), (3600, "3"), (10_080, "7")] {
        assert!(duration(minutes).starts_with(days), "finder: {}", duration(minutes));
        let text = versekit_core::blueprints::duration_text(minutes);
        assert!(text.starts_with(days), "blueprints: {text}");
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn the_cell_and_the_order_show_the_reputation_of_the_giver() {
    let contract = |key: &str, own: i64, other: i64| Contract {
        key: key.into(),
        giver: Some("Giver".into()),
        gains: vec![gain("Other", other), gain("Giver", own)],
        ..Contract::default()
    };
    let (low, high) = (contract("low", 100, 900), contract("high", 200, 1));
    assert_eq!(gain_cell(&low), "+100");
    assert_eq!((low.gain_value(), high.gain_value()), (Some(100), Some(200)), "what the column is ordered by");
}
