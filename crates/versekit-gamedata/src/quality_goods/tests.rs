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

use p4kx_testkit::{DataForgeBuilder, TestInstance, TestRecord, TestStruct, TestType, TestValue};

use super::*;

const Q_IRON: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0001;
const Q_KOPION: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0002;
const Q_PEARL: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0003;
const Q_PLAGUE: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0004;
const Q_TEMPLATE: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0005;
const Q_NAMELESS: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0006;
const Q_SALDYNIUM: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0007;
const Q_QUARTZ: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0008;
const RT_IRON: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0010;
const RT_IRON_REFINED: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0011;
const RT_SALDYNIUM: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0012;
const RT_QUARTZ: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0013;
const HARVEST_KOPION: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0020;
const HARVEST_KOPION_CAVE: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0021;

fn pointer(name: &str) -> TestType {
    TestType::StrongPointer(name.to_string())
}

fn class(name: &str) -> TestType {
    TestType::Class(name.to_string())
}

fn structures(builder: DataForgeBuilder) -> DataForgeBuilder {
    [
        TestStruct::new("CraftingQualityQuantizationRecord").field("steps", TestType::Int32),
        TestStruct::new("ResourceType")
            .field("displayName", TestType::Locale)
            .field("refinedVersion", TestType::Reference)
            .array("qualities", class("QualityLink")),
        TestStruct::new("QualityLink").field("quantization", TestType::Reference),
        TestStruct::new("DataForgeComponentParams"),
        TestStruct::new("EntityClassDefinition").array("Components", pointer("DataForgeComponentParams")),
        TestStruct::new("ResourceContainer").parent("DataForgeComponentParams").field("capacity", class("Capacity")),
        TestStruct::new("Capacity").field("microSCU", TestType::Int32),
    ]
    .into_iter()
    .fold(builder, DataForgeBuilder::structure)
}

fn record(guid: u128, type_name: &str, name: &str) -> TestRecord {
    TestRecord::new(guid, type_name, format!("{type_name}.{name}"), format!("libs/foundry/records/test/{name}.xml"))
}

fn quantization(guid: u128, stem: &str) -> TestRecord {
    record(guid, "CraftingQualityQuantizationRecord", &format!("Quantization_{stem}"))
        .value("steps", TestValue::Int32(4))
}

fn resource(guid: u128, name: &str, key: &str, refined: Option<u128>, links: &[u128]) -> TestRecord {
    let links = links
        .iter()
        .map(|guid| {
            TestValue::Struct(TestInstance::new("QualityLink").value("quantization", TestValue::Reference(*guid)))
        })
        .collect();
    record(guid, "ResourceType", name)
        .value("displayName", TestValue::text(key))
        .value("refinedVersion", refined.map_or(TestValue::Null, TestValue::Reference))
        .value("qualities", TestValue::Array(links))
}

fn harvestable(guid: u128, name: &str, micro: i32) -> TestRecord {
    let container = TestInstance::new("ResourceContainer")
        .value("capacity", TestValue::Struct(TestInstance::new("Capacity").value("microSCU", TestValue::Int32(micro))));
    record(guid, "EntityClassDefinition", name)
        .value("Components", TestValue::Array(vec![TestValue::Struct(container)]))
}

fn forge() -> Vec<u8> {
    structures(DataForgeBuilder::new().version(8))
        .record(quantization(Q_IRON, "Iron"))
        .record(quantization(Q_KOPION, "KopionHorn"))
        .record(quantization(Q_PEARL, "VLKApexPearl"))
        .record(quantization(Q_PLAGUE, "AmioshiPlague"))
        .record(quantization(Q_TEMPLATE, "Template"))
        .record(quantization(Q_NAMELESS, "Nothing"))
        .record(quantization(Q_SALDYNIUM, "Saldynium"))
        .record(quantization(Q_QUARTZ, "Quartz"))
        // Linked by reference, refined: counted in SCU.
        .record(resource(RT_IRON, "Ore_Iron", "@items_commodities_iron_ore", Some(RT_IRON_REFINED), &[Q_IRON]))
        .record(resource(RT_IRON_REFINED, "Iron", "@items_commodities_iron", None, &[]))
        // Found by its name only, without a refined version: in pieces.
        .record(resource(RT_SALDYNIUM, "Ore_Saldynium", "@items_commodities_saldynium_ore", None, &[]))
        // A name that is only a key: the next way is taken.
        .record(resource(RT_QUARTZ, "Raw_Quartz", "@items_commodities_quartz_missing", None, &[Q_QUARTZ]))
        .record(harvestable(HARVEST_KOPION_CAVE, "Harvestable_Kopion_KopionHorn_Cave", 5000))
        .record(harvestable(HARVEST_KOPION, "Harvestable_Kopion_KopionHorn", 1000))
        .build()
}

const INI: &str = "\u{feff}items_commodities_iron_ore=Iron (Ore)\n\
items_commodities_iron_ore=Second line loses\n\
items_commodities_kopionhorn,P=  Kopion Horn  \n\
items_commodities_valakkar_pearl_apex=Valakkar Pearl (Apex)\n\
items_commodities_valakkar_pearl_apex_tier1=Valakkar Pearl (Apex) Tier 1\n\
items_commodities_valakkar_pearl_apex_desc=Not a name\n\
items_commodities_amoishiplague=Amioshi Plague\n\
items_commodities_saldynium_ore=Saldynium (Ore)\n\
items_commodities_quartz=Quartz (Raw)\n";

fn goods() -> Vec<Good> {
    goods_from_dataforge(&forge(), INI.as_bytes()).expect("forge")
}

#[test]
fn each_way_of_naming_and_counting() {
    let found: Vec<(String, &str, Option<f64>)> =
        goods().into_iter().map(|g| (g.name, g.unit.key(), g.piece_scu)).collect();
    assert_eq!(
        found,
        [
            ("Amioshi Plague".to_string(), "stueck", None),
            ("Iron (Ore)".to_string(), "scu", None),
            ("Kopion Horn".to_string(), "stueck", Some(0.001)),
            ("Quartz (Raw)".to_string(), "stueck", None),
            ("Saldynium (Ore)".to_string(), "stueck", None),
            ("Valakkar Pearl (Apex)".to_string(), "stueck", None),
        ],
        "linked, by name, direct key, words with a family, typo; no template, nothing unnamed"
    );
}

/// A database with invented goods: what each has decides how it is counted, never its name.
mod carried {
    use super::*;

    const BOX: u128 = 0x3000_0000_0000_4000_8000_0000_0000_0100;

    fn id(n: u128) -> u128 {
        0x3000_0000_0000_4000_8000_0000_0001_0000 + n
    }

    fn structures(builder: DataForgeBuilder) -> DataForgeBuilder {
        [
            TestStruct::new("ResourceType")
                .field("displayName", TestType::Locale)
                .field("refinedVersion", TestType::Reference)
                .field("defaultCargoContainers", pointer("Boxes"))
                .field("quality", TestType::Reference),
            TestStruct::new("Capacity"),
            TestStruct::new("SCentiCargoUnit").parent("Capacity").field("centiSCU", TestType::Int32),
            TestStruct::new("Boxes").field("oneSCU", TestType::Reference),
            TestStruct::new("DataForgeComponentParams"),
            TestStruct::new("EntityClassDefinition").array("Components", pointer("DataForgeComponentParams")),
            TestStruct::new("ResourceContainer")
                .parent("DataForgeComponentParams")
                .field("capacity", pointer("Capacity"))
                .field("defaultCompositionFillFactor", TestType::Single)
                .array("defaultComposition", class("Entry")),
            TestStruct::new("Entry").field("entry", TestType::Reference),
            TestStruct::new("SEntityComponentCarryableParams").parent("DataForgeComponentParams"),
            TestStruct::new("SAttachableComponentParams")
                .parent("DataForgeComponentParams")
                .field("volume", class("Volume")),
            TestStruct::new("Volume").field("microSCU", TestType::Int32),
        ]
        .into_iter()
        .fold(builder, DataForgeBuilder::structure)
    }

    fn good(n: u128, key: &str, refined: Option<u128>, boxed: bool) -> TestRecord {
        let boxes = boxed.then(|| TestInstance::new("Boxes").value("oneSCU", TestValue::Reference(BOX)));
        record(id(n), "ResourceType", &format!("Thing{n}"))
            .value("displayName", TestValue::text(format!("@items_commodities_{key}")))
            .value("refinedVersion", refined.map_or(TestValue::Null, |n| TestValue::Reference(id(n))))
            .value("defaultCargoContainers", boxes.map_or(TestValue::Null, TestValue::Struct))
    }

    /// An item holding `holds`: `micro` is the room it takes in the inventory, `centi` what it is filled with.
    fn item(n: u128, holds: u128, centi: i32, carried: bool) -> TestRecord {
        filled_item(n, holds, centi, carried, 1.0)
    }

    /// [`item`] filled only to `fill` of its capacity.
    fn filled_item(n: u128, holds: u128, centi: i32, carried: bool, fill: f32) -> TestRecord {
        let entry = TestInstance::new("Entry").value("entry", TestValue::Reference(id(holds)));
        let mut parts = vec![
            TestInstance::new("ResourceContainer")
                .value(
                    "capacity",
                    TestValue::Struct(TestInstance::new("SCentiCargoUnit").value("centiSCU", TestValue::Int32(centi))),
                )
                .value("defaultCompositionFillFactor", TestValue::Single(fill))
                .value("defaultComposition", TestValue::Array(vec![TestValue::Struct(entry)])),
            TestInstance::new("SAttachableComponentParams").value(
                "volume",
                TestValue::Struct(TestInstance::new("Volume").value("microSCU", TestValue::Int32(90))),
            ),
        ];
        if carried {
            parts.push(TestInstance::new("SEntityComponentCarryableParams"));
        }
        record(id(1000 + n), "EntityClassDefinition", &format!("Item{n}"))
            .value("Components", TestValue::Array(parts.into_iter().map(TestValue::Struct).collect()))
    }

    const INI: &str = "items_commodities_shard=Zorblax Shard (Recalled)\n\
items_commodities_noitem=Quuxite\n\
items_commodities_ore=Vexite (Ore)\n\
items_commodities_vexite=Vexite\n\
items_commodities_raw=Plonkium (Raw)\n\
items_commodities_boxed=Snargle\n\
items_commodities_fixed=Wobblestone\n\
items_commodities_sizes=Trimm\n\
items_commodities_slag=Blorp Slag\n\
items_commodities_blorp=Blorp\n\
items_commodities_plonk=Plonkium\n\
items_commodities_graded=Gradium\n\
items_commodities_half=Halfium\n\
items_commodities_duoa=Duo (A)\n\
items_commodities_duob=Duo (B)\n\
items_commodities_solox=Solo (X)\n\
items_commodities_solo=Solo\n";

    #[test]
    fn an_unknown_good_is_carried_only_with_a_hand_item_of_one_size_and_without_boxes_or_refining() {
        let quality = 0x3000_0000_0000_4000_8000_0000_0002_0000;
        let bytes = structures(DataForgeBuilder::new().version(8))
            .structure(TestStruct::new(QUANT_TYPE))
            .record(record(quality, QUANT_TYPE, "Quantization_Gradium"))
            .record(record(BOX, "EntityClassDefinition", "Box1SCU").value("Components", TestValue::Array(Vec::new())))
            .record(good(1, "shard", None, false))
            .record(item(1, 1, 1, true))
            .record(good(2, "noitem", None, false))
            // Refined: the source, and its result under a name of its own.
            .record(good(3, "slag", Some(4), false))
            .record(good(4, "blorp", None, false))
            .record(item(3, 3, 1, true))
            .record(item(4, 4, 1, true))
            // A refined result shares its name with another good: that one stays in SCU too.
            .record(good(5, "ore", Some(6), false))
            .record(good(6, "vexite", None, false))
            .record(good(10, "vexite", None, false))
            .record(item(10, 10, 1, true))
            // A raw good that only shares its name with a boxed one.
            .record(good(11, "raw", None, false))
            .record(item(11, 11, 1, true))
            .record(good(12, "plonk", None, true))
            .record(good(7, "fixed", None, false))
            // An item that cannot be picked up.
            .record(item(7, 7, 1, false))
            // Two hand items that disagree about the size.
            .record(good(8, "sizes", None, false))
            .record(item(8, 8, 1, true))
            .record(item(9, 8, 5, true))
            // A good with a quality is none of these, hand item or not.
            .record(good(13, "graded", None, false).value("quality", TestValue::Reference(quality)))
            .record(item(13, 13, 1, true))
            // Half filled: half a piece of the capacity.
            .record(good(14, "half", None, false))
            .record(filled_item(14, 14, 4, true, 0.5))
            // Names that only differ in brackets: two sizes, or one without a hand item.
            .record(good(15, "duoa", None, false))
            .record(good(16, "duob", None, false))
            .record(item(15, 15, 1, true))
            .record(item(16, 16, 5, true))
            .record(good(17, "solox", None, false))
            .record(good(18, "solo", None, false))
            .record(item(17, 17, 1, true))
            .build();
        let forge = DataForge::open(&bytes).expect("forge");
        assert_eq!(
            carried_goods(&forge, INI.as_bytes()),
            [
                Good { name: "Halfium".into(), unit: Unit::Carried, piece_scu: Some(0.02) },
                Good { name: "Zorblax Shard (Recalled)".into(), unit: Unit::Carried, piece_scu: Some(0.01) },
            ]
        );
        let all = goods_from_dataforge(&bytes, INI.as_bytes()).expect("goods");
        assert!(all.iter().any(|g| g.unit == Unit::Carried && g.name.starts_with("Zorblax")), "{all:?}");
        assert_eq!(all.iter().filter(|g| g.name == "Gradium").count(), 1, "{all:?}");
    }

    #[test]
    fn a_patch_reads_the_file_anew_and_keeps_carried_goods_apart() {
        let dir = std::env::temp_dir().join(format!("versekit-waren-carried-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&dir).expect("dir");
        let archive = dir.join("Data.p4k");
        std::fs::write(&archive, b"archive").expect("archive");
        let file = dir.join(FILE).to_string_lossy().to_string();
        let quality = || (0..MINIMUM).map(|i| Good { name: format!("G{i:02}"), unit: Unit::Scu, piece_scu: None });
        assert_eq!(keep_current_with(&archive, &file, || Ok(quality().collect())), Keep::Written);
        assert!(!std::fs::read_to_string(&file).expect("file").contains("stueckwaren"));

        // A patch brings a new good: another stamp, read anew without anything else.
        std::fs::write(&archive, b"patched archive").expect("patch");
        let new = Good { name: "Zorblax Shard".into(), unit: Unit::Carried, piece_scu: Some(0.00009) };
        assert_eq!(keep_current_with(&archive, &file, || Ok(quality().chain([new]).collect())), Keep::Written);
        let read = versekit_core::jsonio::read_json(&file).expect("file");
        let Some(Json::Array(goods)) = read.get("waren") else { panic!("waren") };
        assert_eq!(goods.len(), MINIMUM, "a carried good is none of the goods with a quality");
        let data = versekit_core::stock_data::StockData::load(|name| dir.join(name).to_string_lossy().into_owned());
        assert!(data.is_piece_good("zorblax shard"));
        assert!(!data.is_piece("Zorblax Shard"), "no material: the stock of materials is not asked");
        assert!(!data.storable().iter().any(|name| name == "Zorblax Shard"));
        assert!(!data.is_piece_good("G01"));
        let paths = versekit_core::paths::Paths::new(versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[("VERSEKIT_HOME", &dir.to_string_lossy())],
            &dir.to_string_lossy(),
        ));
        let sizes = versekit_core::selling::piece_sizes(&paths);
        assert_eq!(sizes.get("zorblax shard"), Some(&0.00009), "{sizes:?}");

        // Only carried goods are no sign that the database was understood.
        std::fs::write(&archive, b"patched again!!!").expect("patch");
        let only = vec![Good { name: "Zorblax Shard".into(), unit: Unit::Carried, piece_scu: Some(0.00009) }];
        assert_eq!(keep_current_with(&archive, &file, || Ok(only)), Keep::TooFew(0));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn words_split_like_the_pattern() {
    assert_eq!(words("QuasiTongue"), ["quasi", "tongue"]);
    assert_eq!(words("VLKApexPearl"), ["vlk", "apex", "pearl"]);
    assert_eq!(words("ABc"), ["a", "bc"]);
    assert_eq!(words("Tier1_ABC"), ["tier", "1", "abc"]);
    assert!(word_hit("vlk", "valakkar_pearl"), "a short word as an abbreviation");
    assert!(!word_hit("valk", "vlakkar"), "the letters must stand in order");
    assert!(!word_hit("plague", "amoishi"));
}

#[test]
fn the_ini_keeps_the_first_line_of_a_key() {
    let texts = parse_ini(INI.as_bytes());
    assert_eq!(texts.get("items_commodities_iron_ore").map(String::as_str), Some("Iron (Ore)"));
    assert_eq!(texts.get("items_commodities_kopionhorn").map(String::as_str), Some("Kopion Horn"));
}

#[test]
fn the_file_is_written_once_per_state_of_the_archive() {
    let dir = std::env::temp_dir().join(format!("versekit-waren-{}", versekit_core::testdir::run_tag()));
    std::fs::create_dir_all(&dir).expect("dir");
    let archive = dir.join("Data.p4k");
    std::fs::write(&archive, b"archive").expect("archive");
    let file = dir.join(FILE).to_string_lossy().to_string();
    let many = |n: usize| (0..n).map(|i| Good { name: format!("G{i:02}"), unit: Unit::Scu, piece_scu: None }).collect();

    assert_eq!(keep_current_with(&archive, &file, || Ok(many(MINIMUM - 1))), Keep::TooFew(MINIMUM - 1));
    assert!(!Path::new(&file).exists(), "too few: nothing is kept");
    assert_eq!(keep_current_with(&archive, &file, || Ok(many(MINIMUM))), Keep::Written);
    let mut read = false;
    assert_eq!(
        keep_current_with(&archive, &file, || {
            read = true;
            Ok(many(MINIMUM))
        }),
        Keep::Current
    );
    assert!(!read, "the same archive is not read again");

    let text = std::fs::read_to_string(&file).expect("file");
    std::fs::write(&file, text.replace("\"format\": 5", "\"format\": 4")).expect("old layout");
    assert_eq!(
        keep_current_with(&archive, &file, || Ok(many(MINIMUM))),
        Keep::Written,
        "an older layout is read again"
    );
    assert_eq!(
        keep_current_with(&archive, &file, || Err(Error::MissingEntry { entry: "Data\\Game2.dcb".into() })),
        Keep::Current
    );
    std::fs::write(&archive, b"patched archive").expect("patch");
    assert!(matches!(
        keep_current_with(&archive, &file, || Err(Error::MissingEntry { entry: "Data\\Game2.dcb".into() })),
        Keep::Failed(_)
    ));
    assert!(std::fs::read_to_string(&file).expect("kept").contains("G19"), "a failed read keeps the list");
    assert_eq!(keep_current_with(&dir.join("none.p4k"), &file, || Ok(many(MINIMUM))), Keep::NoArchive);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn far_fewer_goods_than_the_file_holds_leave_the_file_as_it_is() {
    let dir = std::env::temp_dir().join(format!("versekit-waren-fewer-{}", versekit_core::testdir::run_tag()));
    std::fs::create_dir_all(&dir).expect("dir");
    let archive = dir.join("Data.p4k");
    std::fs::write(&archive, b"archive").expect("archive");
    let file = dir.join(FILE).to_string_lossy().to_string();
    let many = |n: usize| (0..n).map(|i| Good { name: format!("G{i:02}"), unit: Unit::Scu, piece_scu: None }).collect();
    assert_eq!(keep_current_with(&archive, &file, || Ok(many(62))), Keep::Written);
    // Another state of the archive, read with texts that name only 37 of the 62 goods.
    std::fs::write(&archive, b"patched archive").expect("patch");
    assert_eq!(keep_current_with(&archive, &file, || Ok(many(37))), Keep::Fewer { found: 37, before: 62 });
    assert!(std::fs::read_to_string(&file).expect("file").contains("G61"), "the list of 62 stays");
    // Two thirds of the goods are a patch that took some away: the list follows.
    assert_eq!(keep_current_with(&archive, &file, || Ok(many(42))), Keep::Written);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_file_has_the_layout_of_the_python_version() {
    let goods = [
        Good { name: "Iron (Ore)".into(), unit: Unit::Scu, piece_scu: None },
        Good { name: "Kopion Horn".into(), unit: Unit::Piece, piece_scu: Some(0.00092) },
    ];
    assert_eq!(
        file_text("1:2", &goods),
        "{\n \"format\": 5,\n \"stand\": \"1:2\",\n \"waren\": [\n  [\n   \"Iron (Ore)\",\n   \"scu\",\n   null\n  ],\n  \
         [\n   \"Kopion Horn\",\n   \"stueck\",\n   0.00092\n  ]\n ]\n}"
    );
}
