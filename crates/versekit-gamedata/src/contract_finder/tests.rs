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

use versekit_core::paths::Host;
use versekit_core::pypath::Flavor;
use versekit_core::testdir::Dir;

use super::*;

fn object(json: &str) -> Map {
    jsonio::loads(json).expect("json").as_object().cloned().expect("object")
}

/// The reputation table of the tests: one title with every term, one with reputation only, one with neither.
fn table() -> reputation::Table {
    reputation::Table {
        version: "4.10.3-live.1".into(),
        terms: object(
            r#"{"@Full_Title_001": {"rang": "Jr. Contractor", "rep": 800, "rang_max": "Elite Contractor", "rep_max": 95250,
                "warte": [30, 45], "warte_streuung": 10, "teilbar": false, "auftraggeber": "Bit Zeros", "rang_weg": "Head Contractor"},
                "quiet_title": {"warte_streuung": 5, "teilbar": true}}"#,
        ),
        contracts: object(
            r#"{"full_title_001": [{"wer": "Bit Zeros", "was": "Standing", "wieviel": [50, 200]},
                                   {"wer": "Rivals", "was": "Standing", "wieviel": -25}],
                "rep_only_title": [{"wer": "Headhunters", "was": "", "wieviel": 75}, {"wer": "", "was": "", "wieviel": 5}]}"#,
        ),
        regions: object(r#"{"full_title_001": "Pyro (Bloom, Pyro IV), Stanton", "rep_only_title": "  "}"#),
        ..reputation::Table::default()
    }
}

/// The mark of a starter contract in the table reaches the contract of its title.
#[test]
fn a_starter_contract_of_the_table_opens_its_number_of_titles() {
    let table = reputation::Table {
        terms: object(r#"{"@Starter_Title": {"start": 7}, "plain_title": {"rang": "Junior", "rep": 500}}"#),
        ..reputation::Table::default()
    };
    let found = contracts(&table, None, &HashMap::new());
    let starts = |key: &str| by_key(&found, key).starts;
    assert_eq!((starts("starter_title"), starts("plain_title")), (Some(7), None));
}

fn missions() -> HashMap<String, Vec<String>> {
    [
        (
            "Full_Title_001".to_string(),
            vec!["Zeta Rifle".to_string(), "alpha helmet".to_string(), "Zeta Rifle".to_string()],
        ),
        ("Catalog_Only_Title".to_string(), vec!["Beta Legs".to_string()]),
    ]
    .into_iter()
    .collect()
}

fn by_key<'a>(contracts: &'a [Contract], key: &str) -> &'a Contract {
    contracts.iter().find(|c| c.key == key).unwrap_or_else(|| panic!("{key} missing: {contracts:?}"))
}

/// Every title of the table and the catalog is one contract with what the files state of it; what they do not state
/// stays unknown.
#[test]
fn the_contracts_join_the_terms_the_reputation_the_regions_and_the_blueprints() {
    let titles: HashMap<String, String> = [("full_title_001".to_string(), "Recover the [ITEM]".to_string())].into();
    let missions = missions();
    let contracts = contracts(&table(), Some(&missions), &titles);
    let keys: Vec<&str> = contracts.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(
        keys,
        ["catalog_only_title", "full_title_001", "quiet_title", "rep_only_title"],
        "one per title, by key"
    );

    let full = by_key(&contracts, "full_title_001");
    assert_eq!(full.title.as_deref(), Some("Recover the [ITEM]"));
    assert_eq!(full.giver.as_deref(), Some("Bit Zeros"));
    assert_eq!(full.rank_gone.as_deref(), Some("Head Contractor"));
    assert_eq!(
        full.gains,
        [
            Gain { who: "Bit Zeros".into(), kind: "Standing".into(), low: 50, high: 200, unknown: false },
            Gain { who: "Rivals".into(), kind: "Standing".into(), low: -25, high: -25, unknown: false },
        ]
    );
    assert_eq!(full.gain_value(), Some(200));
    assert_eq!((full.waits.cooldown, full.waits.cooldown_spread), (Some((30, 45)), Some(10)));
    assert_eq!(full.shareable, Some(false));
    assert_eq!(full.region.as_deref(), Some("Pyro (Bloom, Pyro IV), Stanton"));
    assert_eq!(full.systems, ["Pyro", "Stanton"]);
    assert_eq!(full.rank, Some(Rank { name: "Jr. Contractor".into(), reputation: 800 }));
    assert_eq!(full.rank_max, Some(Rank { name: "Elite Contractor".into(), reputation: 95250 }));
    assert_eq!(full.blueprints.as_deref(), Some(&["alpha helmet".to_string(), "Zeta Rifle".to_string()][..]));

    // A spread without a cooldown is none; the rest is unknown, not made up.
    let quiet = by_key(&contracts, "quiet_title");
    assert_eq!((quiet.waits.cooldown, quiet.shareable), (None, Some(true)));
    assert_eq!((quiet.title.as_deref(), quiet.giver.as_deref(), quiet.rank.as_ref()), (None, None, None));
    assert!(quiet.gains.is_empty() && quiet.region.is_none() && quiet.systems.is_empty());
    assert_eq!(quiet.blueprints.as_deref(), Some(&[][..]), "the catalog knows no blueprint of it");

    let rep_only = by_key(&contracts, "rep_only_title");
    assert_eq!(
        rep_only.gains,
        [Gain { who: "Headhunters".into(), kind: String::new(), low: 75, high: 75, unknown: false }]
    );
    assert_eq!(rep_only.region, None, "an empty region is none");
    assert_eq!(by_key(&contracts, "catalog_only_title").blueprints.as_deref(), Some(&["Beta Legs".to_string()][..]));

    // Without a catalog the blueprints are unknown.
    let without = contracts_without_catalog();
    assert!(without.iter().all(|c| c.blueprints.is_none()), "{without:?}");
    assert!(!without.iter().any(|c| c.key == "catalog_only_title"));
}

/// Where a contract is taken is read beside its region, and the text filter finds a planet only the places of taking
/// name; a table without the places states none.
#[test]
fn the_places_of_taking_are_read_beside_the_region() {
    let mut with = table();
    with.accept = object(r#"{"full_title_001": "Pyro (Monox)", "rep_only_title": " "}"#);
    let all = contracts(&with, None, &HashMap::new());
    let full = by_key(&all, "full_title_001");
    assert_eq!(full.accept.as_deref(), Some("Pyro (Monox)"));
    assert_eq!(full.region.as_deref(), Some("Pyro (Bloom, Pyro IV), Stanton"), "the region stays what it was");
    assert_eq!(by_key(&all, "rep_only_title").accept, None, "an empty place is none");
    let monox = View { text: "monox".into(), ..View::new() };
    assert!(passes(full, &monox, &HashSet::new()));
    assert!(contracts(&table(), None, &HashMap::new()).iter().all(|contract| contract.accept.is_none()));
}

/// The cooldown of the terms as a list of any length (PTU 5.0 states `[15, 30]`): read from its least to its most, a
/// list with something that is no number says nothing.
#[test]
fn a_cooldown_stated_as_a_list_is_a_span_of_its_least_and_its_most() {
    let of = |json: &str| Waits::of(&object(json)).cooldown;
    assert_eq!(of(r#"{"warte": 45}"#), Some((45, 45)));
    assert_eq!(of(r#"{"warte": [15, 30]}"#), Some((15, 30)));
    assert_eq!(of(r#"{"warte": [30, 15]}"#), Some((15, 30)));
    assert_eq!(of(r#"{"warte": [20]}"#), Some((20, 20)));
    assert_eq!(of(r#"{"warte": [30, 15, 45]}"#), Some((15, 45)));
    assert_eq!(of(r#"{"warte": []}"#), None);
    assert_eq!(of(r#"{"warte": [15, "x"]}"#), None);
}

/// A rank the game data give no name of its own is never shown by its record name.
#[test]
fn a_record_name_is_no_name_of_a_rank() {
    let table = reputation::Table {
        terms: object(
            r#"{"a_title": {"rang": "ReputationStanding_Affinity_Ally", "rep": 1000,
                             "rang_weg": "ReputationStanding_Affinity_Foe", "leiter": "s1"}}"#,
        ),
        ..reputation::Table::default()
    };
    let found = contracts(&table, None, &HashMap::new());
    let a = by_key(&found, "a_title");
    assert_eq!(a.rank, Some(Rank { name: String::new(), reputation: 1000 }));
    assert_eq!(a.rank_gone.as_deref(), Some(""));
    assert_eq!(a.ladder.as_deref(), Some("s1"));
}

/// A gain whose amount the table does not know stays in the contract, marked unknown; it is no gain of zero and the
/// column has no amount to order it by.
#[test]
fn a_gain_of_an_unknown_amount_is_kept_and_marked() {
    let table = reputation::Table {
        contracts: object(
            r#"{"shubin_title": [{"wer": "Shubin", "was": "Standing", "wieviel": null}, {"wer": "Guild", "was": "", "wieviel": 40}],
                "only_unknown_title": [{"wer": "Covalex", "was": "Standing", "wieviel": null}]}"#,
        ),
        ..reputation::Table::default()
    };
    let found = contracts(&table, None, &HashMap::new());
    let shubin = by_key(&found, "shubin_title");
    assert_eq!(
        shubin.gains,
        [
            Gain { who: "Shubin".into(), kind: "Standing".into(), low: 0, high: 0, unknown: true },
            Gain { who: "Guild".into(), kind: String::new(), low: 40, high: 40, unknown: false },
        ]
    );
    assert_eq!(shubin.gain_value(), None, "the column shows the first one, whose amount is not known");
    let only = by_key(&found, "only_unknown_title");
    assert_eq!(only.gains.len(), 1);
    assert_eq!(only.gain_value(), None);
}

fn contracts_without_catalog() -> Vec<Contract> {
    contracts(&table(), None, &HashMap::new())
}

#[test]
fn the_titles_come_from_the_language_file_without_marks_and_with_their_placeholders_named() {
    let ini = "\u{feff}Full_Title_001,P=Recover ~mission(Item|Cargo) at ~mission(location)\r\n\
               full_title_001=A second line of the key\r\n\
               Marked_Title=<EM4>[BP]</EM4> Marked  Contract\r\n\
               Other_Title=Not wanted\r\n\
               Empty_Title=\r\n\
               no equals sign\r\n";
    let wanted: HashSet<String> =
        ["full_title_001", "marked_title", "empty_title", "missing_title"].into_iter().map(String::from).collect();
    let titles = titles_of(ini, &wanted);
    assert_eq!(
        titles.get("full_title_001").map(String::as_str),
        Some("Recover [ITEM] at [LOCATION]"),
        "first line counts"
    );
    assert_eq!(titles.get("marked_title").map(String::as_str), Some("Marked Contract"));
    assert_eq!(titles.len(), 2, "{titles:?}");
}

#[test]
fn the_systems_of_a_region_are_its_parts_outside_the_brackets() {
    assert_eq!(systems_of("Nyx, Pyro (Bloom, Pyro IV), Stanton"), ["Nyx", "Pyro", "Stanton"]);
    assert_eq!(systems_of("Stanton (Crusader, microTech)"), ["Stanton"]);
    assert_eq!(systems_of("Pyro, Pyro (Bloom)"), ["Pyro"]);
    assert!(systems_of("").is_empty());
}

fn sample() -> Vec<Contract> {
    let rank = |name: &str, reputation: i64| Some(Rank { name: name.into(), reputation });
    let contract = |key: &str, title: Option<&str>| Contract {
        key: key.into(),
        title: title.map(str::to_string),
        ..Contract::default()
    };
    let cooldown = |low: i64, high: i64| Waits { cooldown: Some((low, high)), ..Waits::default() };
    vec![
        Contract {
            giver: Some("Headhunters".into()),
            gains: vec![Gain { who: "Headhunters".into(), kind: "Standing".into(), low: 50, high: 50, unknown: false }],
            waits: cooldown(45, 45),
            reward: Some(5_000),
            shareable: Some(true),
            region: Some("Pyro (Bloom)".into()),
            systems: vec!["Pyro".into()],
            rank: rank("Jr. Contractor", 800),
            blueprints: Some(vec!["Arclight Pistol".into()]),
            ..contract("hh_title", Some("Hit the Target"))
        },
        Contract {
            giver: Some("Bit Zeros".into()),
            gains: vec![Gain { who: "Bit Zeros".into(), kind: "Standing".into(), low: 100, high: 300, unknown: false }],
            waits: cooldown(10, 30),
            reward: Some(101_000),
            shareable: Some(false),
            region: Some("Stanton".into()),
            systems: vec!["Stanton".into()],
            rank: rank("Neutral", 0),
            blueprints: Some(Vec::new()),
            ..contract("bz_title", Some("Äther Recovery"))
        },
        Contract {
            giver: Some("Bit Zeros".into()),
            waits: Waits { none: true, ..Waits::default() },
            reward: Some(2_000),
            shareable: Some(true),
            rank: rank("Contractor", 2200),
            blueprints: Some(vec!["Beta Legs".into(), "Gamma Arms".into()]),
            ..contract("bz2_title", None)
        },
        contract("unknown_title", Some("Mystery")),
    ]
}

fn keys(contracts: &[Contract], view: &View) -> Vec<String> {
    arrange(contracts, view, &HashSet::new()).into_iter().map(|at| contracts[at].key.clone()).collect()
}

#[test]
fn the_list_filters_by_text_giver_system_rank_blueprint_and_sharing() {
    let all = sample();
    let view = |change: &dyn Fn(&mut View)| {
        let mut view = View::new();
        change(&mut view);
        keys(&all, &view)
    };
    assert_eq!(view(&|_| {}), ["bz_title", "bz2_title", "hh_title", "unknown_title"], "by title, the key without one");
    assert_eq!(view(&|v| v.text = "aether".into()), ["bz_title"], "umlauts alike");
    assert_eq!(view(&|v| v.text = "ARCLIGHT".into()), ["hh_title"], "a blueprint");
    assert_eq!(view(&|v| v.text = "bloom".into()), ["hh_title"], "a region");
    assert_eq!(view(&|v| v.text = "bz2".into()), ["bz2_title"], "the key");
    assert_eq!(view(&|v| v.giver = Some("Bit Zeros".into())), ["bz_title", "bz2_title"]);
    assert_eq!(view(&|v| v.system = Some("Stanton".into())), ["bz_title"]);
    let held = |name: &str, reputation: i64| Some(Rank { name: name.into(), reputation });
    assert_eq!(
        view(&|v| v.rank = held("Neutral", 0)),
        ["bz_title"],
        "a holder of Neutral takes what starts at Neutral"
    );
    assert_eq!(
        view(&|v| v.rank = held("Jr. Contractor", 800)),
        ["bz_title", "hh_title"],
        "a holder takes what starts at or below its rank, not the contract without a known rank"
    );
    assert_eq!(view(&|v| v.rank = held("Contractor", 2200)), ["bz_title", "bz2_title", "hh_title"]);
    let none = HashSet::new();
    assert_eq!(without_rank(&all, &View::new(), &none), 1, "the contract without a rank");
    let mut shareable = View::new();
    shareable.shareable = true;
    shareable.rank = held("Contractor", 2200);
    assert_eq!(without_rank(&all, &shareable, &none), 0, "the one without a rank is not shareable either");
    assert_eq!(view(&|v| v.with_blueprint = true), ["bz2_title", "hh_title"], "an empty list is no blueprint");
    assert_eq!(view(&|v| v.shareable = true), ["bz2_title", "hh_title"], "unknown is not shareable");
    assert!(
        view(&|v| {
            v.giver = Some("Headhunters".into());
            v.system = Some("Stanton".into());
        })
        .is_empty()
    );
}

/// A highest rank keeps a holder of a higher rank from the contract; a contract without one takes every rank above its
/// lowest; a rank of another scale takes none.
#[test]
fn a_highest_rank_keeps_higher_ranks_out() {
    let rank = |name: &str, reputation: i64| Rank { name: name.into(), reputation };
    let capped =
        Contract { rank: Some(rank("Neutral", 0)), rank_max: Some(rank("Contractor", 2200)), ..Contract::default() };
    let open = Contract { rank: Some(rank("Neutral", 0)), ..Contract::default() };
    assert!(takes(&capped, &rank("Contractor", 2200), None), "the highest rank itself still gets it");
    assert!(!takes(&capped, &rank("Sr. Contractor", 5800), None));
    assert!(takes(&open, &rank("Sr. Contractor", 5800), None));
    assert!(!takes(&Contract::default(), &rank("Neutral", 0), None), "an unknown lowest rank is not guessed");
    let scaled = Contract { ladder: Some("work".into()), ..open };
    assert!(takes(&scaled, &rank("Neutral", 0), Some("work")));
    assert!(!takes(&scaled, &rank("Neutral", 0), Some("hunt")), "reputations of two scales are not compared");
}

/// The blueprints of a system are those the catalog names for it; the count, the filter "missing" and the sort follow
/// the system chosen.
#[test]
fn the_blueprints_follow_the_system_chosen() {
    let names = |list: &[&str]| list.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    let contract = Contract {
        key: "a".into(),
        systems: names(&["Nyx", "Stanton"]),
        blueprints: Some(names(&["Alpha", "Beta", "Loose"])),
        by_system: vec![("Nyx".into(), names(&["Alpha"])), ("Stanton".into(), names(&["Alpha", "Beta"]))],
        ..Contract::default()
    };
    assert_eq!(
        contract.blueprint_groups(None),
        [(Some("Nyx"), vec!["Alpha"]), (Some("Stanton"), vec!["Alpha", "Beta"]), (None, vec!["Loose"])]
    );
    assert_eq!(contract.blueprints_in(None), ["Alpha", "Beta", "Loose"], "each once");
    assert_eq!(contract.blueprints_in(Some("Nyx")), ["Alpha", "Loose"]);
    let have: HashSet<String> = [name_key("Alpha"), name_key("Loose")].into_iter().collect();
    let all = [contract];
    let missing = |system: &str| {
        let view = View { missing: true, system: Some(system.into()), ..View::new() };
        arrange(&all, &view, &have).len()
    };
    assert_eq!(missing("Nyx"), 0, "Nyx: all owned");
    assert_eq!(missing("Stanton"), 1, "Stanton: Beta is missing");
}

/// Each column sorts both ways; a contract without the value stands last either way.
#[test]
fn the_list_sorts_by_each_column_and_unknown_values_stand_last_either_way() {
    let all = sample();
    let sorted = |column: Column, ascending: bool| keys(&all, &View { sort: column, ascending, ..View::new() });
    assert_eq!(sorted(Column::Title, true), ["bz_title", "bz2_title", "hh_title", "unknown_title"]);
    assert_eq!(sorted(Column::Title, false), ["unknown_title", "hh_title", "bz2_title", "bz_title"]);
    assert_eq!(sorted(Column::Rank, true), ["bz_title", "hh_title", "bz2_title", "unknown_title"]);
    assert_eq!(sorted(Column::Rank, false), ["bz2_title", "hh_title", "bz_title", "unknown_title"]);
    assert_eq!(sorted(Column::Gain, true), ["hh_title", "bz_title", "bz2_title", "unknown_title"]);
    assert_eq!(sorted(Column::Gain, false), ["bz_title", "hh_title", "bz2_title", "unknown_title"]);
    assert_eq!(sorted(Column::Reward, true), ["bz2_title", "hh_title", "bz_title", "unknown_title"]);
    assert_eq!(sorted(Column::Reward, false), ["bz_title", "hh_title", "bz2_title", "unknown_title"]);
    assert_eq!(sorted(Column::Cooldown, true), ["bz2_title", "bz_title", "hh_title", "unknown_title"], "none first");
    assert_eq!(sorted(Column::Cooldown, false), ["hh_title", "bz_title", "bz2_title", "unknown_title"]);
    assert_eq!(sorted(Column::Blueprints, true), ["bz_title", "hh_title", "bz2_title", "unknown_title"]);
    assert_eq!(sorted(Column::Blueprints, false), ["bz2_title", "hh_title", "bz_title", "unknown_title"]);

    let mut view = View::new();
    view.sort_by(Column::Gain);
    assert_eq!((view.sort, view.ascending), (Column::Gain, false), "the most first");
    view.sort_by(Column::Gain);
    assert_eq!((view.sort, view.ascending), (Column::Gain, true), "the same column turns");
    view.sort_by(Column::Reward);
    assert_eq!((view.sort, view.ascending), (Column::Reward, false), "the most first");
    view.sort_by(Column::Rank);
    assert_eq!((view.sort, view.ascending), (Column::Rank, true), "the lowest first");
}

#[test]
fn the_choices_are_every_giver_and_system_once_and_the_ranks_are_those_of_the_givers_scales() {
    let mut all = sample();
    all.push(Contract { key: "again".into(), systems: vec!["Nyx".into(), "Pyro".into()], ..Contract::default() });
    let choices = Choices::of(&all);
    assert_eq!(choices.givers, ["Bit Zeros", "Headhunters"]);
    assert_eq!(choices.systems, ["Nyx", "Pyro", "Stanton"]);

    let ranks = |finder: &Finder, giver: &str| {
        finder
            .ranks_of(giver)
            .into_iter()
            .map(|(scale, rank)| (scale.unwrap_or_default(), rank.name, rank.reputation))
            .collect::<Vec<_>>()
    };
    let row = |scale: &str, name: &str, reputation: i64| (scale.to_string(), name.to_string(), reputation);
    let without = Finder { contracts: all.clone(), ..Finder::default() };
    assert_eq!(
        ranks(&without, "Bit Zeros"),
        [row("", "Neutral", 0), row("", "Contractor", 2200)],
        "without scales the lowest ranks of the contracts"
    );
    for contract in &mut all {
        if contract.giver.as_deref() == Some("Bit Zeros") {
            contract.ladder = Some("work".into());
        }
    }
    let scales =
        ladders_of(&object(r#"{"work": [["Applicant", 0], ["Head", 10250], ["ReputationStanding_X", 20000]]}"#));
    let with = Finder { contracts: all, ladders: scales, ..Finder::default() };
    let found = ranks(&with, "Bit Zeros");
    assert_eq!(found.len(), 3, "every rank of the scale, also those no contract starts at: {found:?}");
    assert_eq!(found[1], row("work", "Head", 10250));

    // Of two scales the one most contracts are on comes first, whatever their ids.
    let contract =
        |scale: &str| Contract { giver: Some("Two".into()), ladder: Some(scale.into()), ..Contract::default() };
    let both = Finder {
        contracts: vec![contract("one_rare"), contract("two_main"), contract("two_main")],
        ladders: ladders_of(&object(r#"{"one_rare": [["Rare", 0]], "two_main": [["Main", 0]]}"#)),
        ..Finder::default()
    };
    assert_eq!(ranks(&both, "Two"), [row("two_main", "Main", 0), row("one_rare", "Rare", 0)]);
    assert_eq!((both.on_ladder("Two", "two_main"), both.on_ladder("Two", "one_rare")), (2, 1));
    assert_eq!(both.on_ladder("Other", "two_main"), 0, "contracts of another giver do not count");
}

/// A description is the text of the game: without what VerseKit wrote, the stored original first, without emphasis
/// tags, with real line breaks.
#[test]
fn a_description_is_read_as_the_game_states_it() {
    let ini = format!(
        "\u{feff}first_desc=Take the <EM4>box</EM4>.\\nBring it <Keine>.{}\\n\\nADDED{}\r\n\
         second_desc,P=Changed text\r\n\
         second_desc=Second line\r\n\
         third_desc=Not wanted\r\n",
        form::OPEN,
        form::CLOSE
    );
    let wanted: HashSet<String> = ["first_desc", "second_desc"].into_iter().map(String::from).collect();
    let originals = object(r#"{"second_desc,P": "The original of ~mission(Location|Address)"}"#);
    let found = descriptions_of(&ini, &wanted, &originals);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found["first_desc"], "Take the box.\nBring it <Keine>.");
    assert_eq!(found["second_desc"], "The original of ~mission(Location|Address)");
    assert_eq!(fill_placeholders(&found["second_desc"], |name| format!("[{name}]")), "The original of [Location]");
}

/// The files of a data folder and the language file of the game folder given from outside.
#[test]
fn the_finder_reads_the_files_of_the_data_folder_and_the_game() {
    let dir = Dir::new("auftragsfinder-laden");
    let home = dir.path().join("daten");
    let game = dir.path().join("LIVE");
    std::fs::create_dir_all(game.join("data").join("Localization").join("english")).unwrap();
    std::fs::write(game.join("Game.log"), "").unwrap();
    std::fs::write(
        game.join("data").join("Localization").join("english").join("global.ini"),
        "\u{feff}Full_Title_001=Recover the Data\r\nQuiet_Title=Quiet Work\r\nFull_Desc=Go there.\r\n",
    )
    .unwrap();
    let (home_text, game_text) = (home.to_string_lossy().into_owned(), game.to_string_lossy().into_owned());
    let paths = Paths::new(Host::new(
        Flavor::native(),
        &[
            (versekit_core::envvars::ENV_HOME, home_text.as_str()),
            (versekit_core::envvars::ENV_NO_NET, "1"),
            (versekit_core::paths::ENV_INSTALL_DIR, game_text.as_str()),
        ],
        &home_text,
    ));
    assert!(load(&paths).contracts.is_empty(), "nothing stored, nothing listed");
    let before = Stamps::of(&paths);

    let table = r#"{"format": 3, "version": "4.10.3-live.1",
        "auftraege": {"full_title_001": [{"wer": "Bit Zeros", "was": "Standing", "wieviel": 100}]},
        "regionen": {"full_title_001": "Stanton"}, "datenfehler": "",
        "angaben": {"full_title_001": {"rang": "Neutral", "rep": 0, "warte": 15, "teilbar": true, "auftraggeber": "Bit Zeros"},
                    "quiet_title": {}},
        "angaben_quelle": "spieldaten"}"#;
    let catalog = r#"{"version": "4.10.3-live.1", "bauplaene": {"x": {"n": "X"}},
        "missionen": {"Full_Title_001": {"bp": ["X"], "uec": 68000, "text_key": "@Full_Desc",
                                          "je_system": {"Stanton": ["X"]}}}}"#;
    let table_file = paths.app_file(reputation::CACHE_FILE);
    std::fs::create_dir_all(std::path::Path::new(&table_file).parent().unwrap()).unwrap();
    std::fs::write(&table_file, table).unwrap();
    std::fs::write(paths.app_file(versekit_core::catalog_cache::LIST_CACHE_FILE), catalog).unwrap();
    assert_ne!(Stamps::of(&paths), before, "the stamps see the files");

    let finder = load(&paths);
    assert_eq!(finder.version, "4.10.3-live.1");
    let full = by_key(&finder.contracts, "full_title_001");
    assert_eq!(full.title.as_deref(), Some("Recover the Data"));
    assert_eq!(full.giver.as_deref(), Some("Bit Zeros"));
    assert_eq!((full.waits.cooldown, full.shareable), (Some((15, 15)), Some(true)));
    assert_eq!((full.reward, full.description.as_deref()), (Some(68_000), Some("Go there.")));
    assert_eq!(full.by_system, [("Stanton".to_string(), vec!["X".to_string()])]);
    assert_eq!(full.systems, ["Stanton"]);
    assert_eq!(full.blueprints.as_deref(), Some(&["X".to_string()][..]));
    let quiet = by_key(&finder.contracts, "quiet_title");
    assert_eq!(quiet.title.as_deref(), Some("Quiet Work"));
    assert_eq!(quiet.blueprints.as_deref(), Some(&[][..]));
}

/// A catalog as the game data write it: a frame whose title is a placeholder names the titles shown in its place
/// (`zeigt`). The frame is not listed; its targets are.
#[test]
fn a_frame_of_the_catalog_is_not_listed() {
    let dir = Dir::new("auftragsfinder-rahmen");
    let home = dir.path().join("daten");
    let game = dir.path().join("LIVE");
    std::fs::create_dir_all(game.join("data").join("Localization").join("english")).unwrap();
    std::fs::write(game.join("Game.log"), "").unwrap();
    std::fs::write(
        game.join("data").join("Localization").join("english").join("global.ini"),
        "\u{feff}Recovery_Title=~mission(Contractor|RecoverItemTitle)\r\n\
         Zeros_Title_001=Recover the Box\r\n\
         Saints_Title_001=Take the Box\r\n\
         Partly_Title=~mission(Contractor|PartlyTitle)\r\n\
         Lonely_Title=~mission(Contractor|LonelyTitle)\r\n\
         Bare_Title=~mission(Contractor|BareTitle): ~mission(Target)\r\n\
         Bounty_Title=Bounty: ~mission(Target)\r\n",
    )
    .unwrap();
    let (home_text, game_text) = (home.to_string_lossy().into_owned(), game.to_string_lossy().into_owned());
    let paths = Paths::new(Host::new(
        Flavor::native(),
        &[
            (versekit_core::envvars::ENV_HOME, home_text.as_str()),
            (versekit_core::envvars::ENV_NO_NET, "1"),
            (versekit_core::paths::ENV_INSTALL_DIR, game_text.as_str()),
        ],
        &home_text,
    ));
    let catalog = r#"{"version": "5.0.0-live.1", "bauplaene": {"x": {"n": "A"}},
        "missionen": {
            "Recovery_Title": {"bp": ["A", "B"], "zeigt": ["Zeros_Title_001", "Saints_Title_001", "Gone_Title"]},
            "Zeros_Title_001": {"bp": ["A"]},
            "Saints_Title_001": {"bp": ["B"]},
            "Partly_Title": {"bp": ["A", "C"], "zeigt": ["Zeros_Title_001"]},
            "Lonely_Title": {"bp": ["A"]},
            "Bounty_Title": {"bp": []}}}"#;
    let table = r#"{"format": 3, "version": "5.0.0-live.1", "auftraege": {}, "regionen": {}, "datenfehler": "",
        "angaben": {"bare_title": {"teilbar": true}, "untitled_title": {}}, "angaben_quelle": "spieldaten"}"#;
    let table_file = paths.app_file(reputation::CACHE_FILE);
    std::fs::create_dir_all(std::path::Path::new(&table_file).parent().unwrap()).unwrap();
    std::fs::write(&table_file, table).unwrap();
    std::fs::write(paths.app_file(versekit_core::catalog_cache::LIST_CACHE_FILE), catalog).unwrap();

    let found = load(&paths).contracts;
    let listed: Vec<(&str, Option<&str>)> = found.iter().map(|c| (c.key.as_str(), c.title.as_deref())).collect();
    assert_eq!(
        listed,
        [
            ("bounty_title", Some("Bounty: [TARGET]")),
            // Its targets lack a blueprint of it, or it names none: it stays, under its key.
            ("lonely_title", None),
            ("partly_title", None),
            ("saints_title_001", Some("Take the Box")),
            ("untitled_title", None),
            ("zeros_title_001", Some("Recover the Box")),
        ]
    );
    let partly = by_key(&found, "partly_title");
    assert_eq!(partly.blueprints.as_deref(), Some(&["A".to_string(), "C".to_string()][..]));
}

#[test]
fn a_title_of_placeholders_alone_is_told_from_one_with_words() {
    for title in ["[CONTRACTOR]", "[NAME]: [TARGET]", " [A] - [B] "] {
        assert!(only_placeholders(title), "{title}");
    }
    for title in ["Bounty: [TARGET]", "[TARGET] Wanted", "[ITEM] 2", "Plain", "", "[open", ": -"] {
        assert!(!only_placeholders(title), "{title}");
    }
}

/// The enemies of a title come from the part `gegner` of the table; a title without an entry has none, and the names
/// of the ships are read only where a table has enemies.
#[test]
fn the_enemies_of_the_table_belong_to_their_titles() {
    use versekit_core::contract_enemies::{Enemies, Entry, Mark, Section, Slot, Wave, entry_value};
    let same = Entry::Same(Enemies {
        factions: vec!["Criminal".into()],
        sections: vec![Section {
            waves: vec![Wave {
                name: "Wave1".into(),
                slots: vec![Slot { choices: vec![Mark::new(Some("Gladius"), Some("Hard"))], low: 1, high: 2 }],
            }],
        }],
    });
    let mut with = table();
    with.enemies = vec![("full_title_001".into(), entry_value(&same))];
    let contracts = contracts(&with, None, &HashMap::new());
    assert_eq!(by_key(&contracts, "full_title_001").enemies, Some(same));
    assert_eq!(by_key(&contracts, "quiet_title").enemies, None);
}

/// A model finds its ship by the id without the maker's code, also where only a variant of the id has that ship; an
/// id of its own wins over the variant of another, and a key two names share names none.
#[test]
fn a_model_is_named_by_the_ship_that_has_its_id() {
    let home = Dir::new("finder-ship-names");
    let text = home.path().to_string_lossy().into_owned();
    let paths = Paths::new(Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &text)], &text));
    let file = paths.app_file(versekit_core::erkul_slots::GAME_SHIPS_FILE);
    std::fs::create_dir_all(std::path::Path::new(&file).parent().unwrap()).unwrap();
    std::fs::write(
        &file,
        r#"{"schiffe": {
            "a": {"id": "AEGS_Hammerhead_GS", "name": "Aegis Hammerhead"},
            "b": {"id": "MISC_Hull_A", "name": "MISC Hull A"},
            "c": {"id": "DRAK_Cutter", "name": "Drake Cutter"},
            "d": {"id": "DRAK_Cutter_Base", "name": "Drake Cutter Second"},
            "e": {"id": "ABCD_Twin", "name": "First Twin"},
            "f": {"id": "EFGH_Twin", "name": "Second Twin"}}}"#,
    )
    .unwrap();
    let names = ship_names(&paths);
    let named = |tail: &str| names.get(&enemies::model_key(tail)).map(String::as_str);
    assert_eq!(named("Hammerhead"), Some("Aegis Hammerhead"));
    assert_eq!(named("HullA"), Some("MISC Hull A"));
    assert_eq!(named("Cutter"), Some("Drake Cutter"));
    assert_eq!(named("Twin"), None);
}

/// A stand of a made-up build with `contracts` in the tables and their titles in the texts.
fn stand_of(build: &str, contracts: &[&str]) -> versekit_core::stands::Stand {
    use versekit_core::stands::{Area, Entry, Leaf, Stand};
    let mut stand = Stand::new("LIVE", build, "2026-01-01", "test");
    for name in contracts {
        let key = name.to_lowercase();
        let mut terms = Entry::new();
        terms.insert("auftraggeber".into(), Leaf::Text("Bit Zeros".into()));
        let area: &mut Area = stand.areas.entry("auftragsruf.angaben".into()).or_default();
        area.entries.insert(key, terms);
        stand.areas.entry("texte.en".into()).or_default().entries.insert((*name).into(), Entry::new());
    }
    stand
}

/// The finder, its drop-down and the page of the patch changes name the same number of new contracts for the same two
/// stands.
#[test]
fn every_display_says_the_same_number_of_new_contracts() {
    use versekit_core::change_names::Names;
    use versekit_core::change_view::{self, SectionId};
    use versekit_core::language::{Choice, set_thread_language};
    use versekit_core::{new_contracts, stand_diff};

    set_thread_language(Choice::De);
    let dir = Dir::new("auftragsfinder-neu");
    let home = dir.path().join("daten");
    std::fs::create_dir_all(&home).unwrap();
    let home_text = home.to_string_lossy().into_owned();
    let paths = Paths::new(Host::new(
        Flavor::native(),
        &[(versekit_core::envvars::ENV_HOME, home_text.as_str()), (versekit_core::envvars::ENV_NO_NET, "1")],
        &home_text,
    ));
    // Two of the three new ones share their title, and one of those has the title of an old contract.
    let old = stand_of("9.0.0-live.1", &["Old_Title"]);
    let new = stand_of("9.1.0-live.2", &["Old_Title", "New_A_Title", "New_B_Title", "New_C_Title"]);
    let comparison = stand_diff::compare(&old, &new);
    let before = Stamps::of(&paths);
    stand_diff::write_patch(&paths, &comparison).unwrap();
    assert_ne!(Stamps::of(&paths), before, "the stamps see a new comparison");

    let table = r#"{"format": 3, "version": "9.1.0-live.2", "regionen": {}, "datenfehler": "", "auftraege": {},
        "angaben": {"old_title": {}, "new_a_title": {}, "new_b_title": {}, "new_c_title": {}},
        "angaben_quelle": "spieldaten"}"#;
    std::fs::write(paths.app_file(reputation::CACHE_FILE), table).unwrap();
    let finder = load(&paths);
    let number = new_contracts::between(&old, &new).unwrap().len();
    assert_eq!(number, 3);
    let choices = Choices::of(&finder.contracts);
    assert_eq!(choices.patches, [("9.1.0".to_string(), number)]);
    let view = View { patch: Some("9.1.0".into()), ..View::new() };
    assert_eq!(arrange(&finder.contracts, &view, &HashSet::new()).len(), number);

    let names = Names::parse("Old_Title=Haul\nNew_A_Title=Haul\nNew_B_Title=Carry\nNew_C_Title=Carry\n");
    let page = change_view::build(&old, &new, &names);
    let section = page.sections.iter().find(|s| s.id == SectionId::Missions).unwrap();
    assert_eq!(section.counts, format!("{number} neu"));
    let cards: Vec<&str> = section.parts.iter().flat_map(|p| p.cards.iter()).map(|c| c.sub.as_str()).collect();
    assert_eq!(cards, [format!("{number} neu")]);
    set_thread_language(Choice::Auto);
}
