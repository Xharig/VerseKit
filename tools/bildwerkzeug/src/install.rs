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

//! A made-up installation of Star Citizen with a data folder of VerseKit, in a throwaway folder: the pages
//! that read the game folder (`Game.log`, `user.cfg`, `attributes.xml`, `actionmaps.xml`) and the data folder
//! (settings, price lists) show something on it. Everything in it is invented except the price lists of the
//! market, which are public data and copied from a folder given with `--markt`; nothing of the computer is
//! read or written outside the throwaway folder, and the Basetool cannot go out.

use std::path::{Path, PathBuf};

use versekit_core::envvars::{ENV_HOME, ENV_NO_NET};
use versekit_core::paths::{ENV_INSTALL_DIR, Host};

/// The sticks and the pedals of the made-up installation: slot, name, id. They are the ones plugged into the
/// computer the pictures are made on: the page "Steuerung" lists what the system reports next to what the game
/// knows, and the two must be the same devices.
const DEVICES: [(u32, &str, &str); 3] = [
    (0, "RIGHT VPC Stick WarBRD-D", "43F43344-0000-0000-0000-504944564944"),
    (1, "LEFT VPC Stick WarBRD-D", "03F33344-0000-0000-0000-504944564944"),
    (2, "VPC Rudder Pedals", "01F83344-0000-0000-0000-504944564944"),
];

/// The handle of the made-up player, in the language of the pictures.
pub fn player() -> &'static str {
    if english() { "SamplePlayer" } else { "Beispielspieler" }
}

/// The handle of the second account of the made-up player.
pub fn second_player() -> &'static str {
    if english() { "SecondAccount" } else { "Zweitkonto" }
}

/// Whether the pictures are drawn in English.
fn english() -> bool {
    versekit_core::language::current() == versekit_core::language::Lang::En
}

/// The price lists of the market and the slots and parts of the ships (read from the game data and from erkul)
/// that are copied from the folder given: public data, no data of the player.
const MARKET_FILES: [&str; 11] = [
    "laeden-katalog.json",
    "laeden.json",
    "schiffe.json",
    "verkauf.json",
    "preise.json",
    "bergung.json",
    "spiel-schiffe.json",
    "spiel-teile.json",
    "erkul-schiffe.json",
    "erkul-teile.json",
    "werte-spieldaten.json",
];

/// The texts of the game (`global.ini`): a contract title with the blueprint mark of this tool and the names of the
/// ships of the made-up fleet.
const GLOBAL_INI: &str = "mission_title_retake=Retake the Outpost <EM4>[BP 2/3]</EM4>\n\
vehicle_NameANVL_Hornet_F7C_M_Mk2=F7C-M Super Hornet Mk II\n\
vehicle_NameRSI_Meteor=Meteor\n\
vehicle_NameDRAK_Cutlass_Black=Cutlass Black\n\
vehicle_NameMISC_Prospector=Prospector\n\
vehicle_NameAEGS_Avenger_Titan=Avenger Titan\n";

/// The own names of the made-up fleet (`asop.json`): the Super Hornet named and starred, so it stands first.
const SHIP_NAMES: &str = r#"{"format": 1, "namen": {"vehicle_NameANVL_Hornet_F7C_M_Mk2": {"name": "Nachtfalke", "stern": true}}}
"#;

/// The fleet of the made-up player (`hangar.json`): ships with slots in the game data, nothing equipped yet.
const HANGAR: &str = r#"{"format": 1, "schiffe": [
 {"name": "F7C-M Super Hornet Mk II", "hersteller": "Anvil Aerospace", "hkurz": "ANVL", "kurz": "ANVL_Hornet_F7CM_Mk2", "herkunft": "pledge", "lti": true, "einsatzbereit": true, "belegung": {}},
 {"name": "Meteor", "hersteller": "Roberts Space Industries", "hkurz": "RSI", "kurz": "RSI_Meteor", "herkunft": "pledge", "lti": true, "belegung": {}},
 {"name": "Cutlass Black", "hersteller": "Drake Interplanetary", "hkurz": "DRAK", "kurz": "DRAK_Cutlass_Black", "herkunft": "pledge", "versicherung": 120, "einsatzbereit": true, "belegung": {}},
 {"name": "Prospector", "hersteller": "Musashi Industrial & Starflight Concern", "hkurz": "MISC", "kurz": "MISC_Prospector", "herkunft": "pledge", "versicherung": 6, "belegung": {}},
 {"name": "Avenger Titan", "hersteller": "Aegis Dynamics", "hkurz": "AEGS", "kurz": "AEGS_Avenger_Titan", "herkunft": "ingame", "belegung": {}}]}
"#;

/// What the log of the game says at its start: the account, the computer, the graphics card, the class of
/// the game and the connected devices.
fn game_log() -> String {
    let mut text = String::new();
    let player = player();
    text.push_str(&format!("<Legacy login response> [CIG-net] User Login Success - Handle[{player}] - Time\n"));
    for line in [
        "Host CPU: AMD Ryzen 7 5800X3D 8-Core Processor",
        "Logical CPU Count: 16",
        "32678MB physical memory installed",
        "[VK] Chosen Vulkan GPU Device (NVIDIA GeForce RTX 4070) Driver Version (581.57.0) Vulkan API (1.4.312)",
        "GPU: DedicatedVidMemMB = 12282",
        "Current display mode is 2560x1440",
        "GPU: DLSS Support = Available",
        "CPU benchmark: 12.5 ms (int+mem), 9.25 ms (fp+mem)",
        "GPU benchmark: 3.5 ms",
        "Performance Index: 171.40 (CPU), 448.90 (GPU)",
        "Final rating: Machine class 4",
    ] {
        text.push_str(&format!("<2026-11-01T19:02:11.000Z> {line}\n"));
    }
    for (slot, name, id) in DEVICES {
        text.push_str(&format!("Connected joystick{slot}:  {name}  {{{id}}}\n"));
    }
    text
}

/// The file `actionmaps.xml` of the game: the devices with their dead zone and saturation, and the bindings of
/// the flight axes.
fn actionmaps() -> String {
    let mut text = String::from(
        "<ActionMaps>\n <ActionProfiles version=\"1\" optionsVersion=\"2\" rebindVersion=\"2\" profileName=\"default\">\n",
    );
    for (slot, name, id) in DEVICES {
        let (dead, saturation) = if slot == 2 { ("0.1", "0.9") } else { ("0.15", "0.85") };
        text.push_str(&format!("  <deviceoptions name=\"{name}  {{{id}}}\">\n"));
        for axis in ["x", "y", "rotz"] {
            text.push_str(&format!("   <option input=\"{axis}\" deadzone=\"{dead}\"/>\n"));
            text.push_str(&format!("   <option input=\"{axis}\" saturation=\"{saturation}\"/>\n"));
        }
        text.push_str("  </deviceoptions>\n");
    }
    for (slot, name, id) in DEVICES {
        text.push_str(&format!(
            "  <options type=\"joystick\" instance=\"{}\" Product=\"{name}  {{{id}}}\">\n",
            slot + 1
        ));
        text.push_str("   <flight_move_pitch exponent=\"1.5\"/>\n   <flight_move_roll exponent=\"1.2\"/>\n");
        text.push_str("  </options>\n");
    }
    text.push_str(
        "  <actionmap name=\"spaceship_movement\">\n\
   <action name=\"v_pitch\"><rebind input=\"js1_y\"/></action>\n\
   <action name=\"v_yaw\"><rebind input=\"js1_x\"/></action>\n\
   <action name=\"v_roll\"><rebind input=\"js1_z\"/></action>\n\
   <action name=\"v_strafe_vertical\"><rebind input=\"js2_y\"/></action>\n\
   <action name=\"v_strafe_lateral\"><rebind input=\"js2_x\"/></action>\n\
   <action name=\"v_strafe_longitudinal\"><rebind input=\"js3_slider1\"/></action>\n\
   <action name=\"v_afterburner\"><rebind input=\"js1_button7\"/></action>\n\
   <action name=\"v_ifcs_speed_limiter_toggle\"><rebind input=\"js1_button17\"/></action>\n\
   <action name=\"v_ifcs_vector_decoupling_toggle\"><rebind input=\"js1_button18\"/></action>\n\
   <action name=\"v_toggle_landing_system\"><rebind input=\"js1_button14\"/></action>\n\
  </actionmap>\n\
  <actionmap name=\"seat_general\">\n\
   <action name=\"v_eject\"><rebind input=\"js1_button10\"/></action>\n\
   <action name=\"v_toggle_quantum_mode\"><rebind input=\"js2_button13\"/></action>\n\
   <action name=\"v_toggle_all_doors\"><rebind input=\"js2_button28\"/></action>\n\
   <action name=\"v_toggle_mining_mode\"><rebind input=\"js2_button29\"/></action>\n\
   <action name=\"v_toggle_scan_mode\"><rebind input=\"js2_button30\"/></action>\n\
   <action name=\"v_toggle_guns_mode\"><rebind input=\"js1_button16\"/></action>\n\
  </actionmap>\n\
  <actionmap name=\"spaceship_weapons\">\n\
   <action name=\"v_attack1_group1\"><rebind input=\"js1_button1\"/></action>\n\
   <action name=\"v_attack1_group2\"><rebind input=\"js1_button2\"/></action>\n\
  </actionmap>\n\
  <actionmap name=\"spaceship_targeting_advanced\">\n\
   <action name=\"v_target_under_reticle\"><rebind input=\"js1_button8\"/></action>\n\
   <action name=\"v_target_cycle_in_view_fwd\"><rebind input=\"js1_button9\"/></action>\n\
   <action name=\"v_target_cycle_attacker_fwd\"><rebind input=\"js1_button11\"/></action>\n\
   <action name=\"v_target_cycle_hostile_back\"><rebind input=\"js1_button12\"/></action>\n\
  </actionmap>\n\
  <actionmap name=\"spaceship_targeting\">\n\
   <action name=\"v_target_lock_selected\"><rebind input=\"js1_button15\"/></action>\n\
  </actionmap>\n\
  <actionmap name=\"spaceship_view\">\n\
   <action name=\"v_view_yaw\"><rebind input=\"js1_rotx\"/></action>\n\
   <action name=\"v_view_pitch\"><rebind input=\"js1_roty\"/></action>\n\
  </actionmap>\n </ActionProfiles>\n</ActionMaps>\n",
    );
    text
}

/// The file `attributes.xml` of the game: the graphics settings the page of the graphics reads and the field of
/// view the page "Blickwinkel" reads.
const ATTRIBUTES: &str = "<Attributes Version=\"35\">\r\n <Attr name=\"FOV\" value=\"58.0\"/>\r\n \
<Attr name=\"Width\" value=\"2560\"/>\r\n <Attr name=\"Height\" value=\"1440\"/>\r\n \
<Attr name=\"WindowMode\" value=\"2\"/>\r\n <Attr name=\"VSync\" value=\"0\"/>\r\n \
<Attr name=\"SysSpec\" value=\"3\"/>\r\n <Attr name=\"Upscaling\" value=\"0\"/>\r\n \
<Attr name=\"MotionBlur\" value=\"0\"/>\r\n <Attr name=\"FilmGrain\" value=\"0\"/>\r\n \
<Attr name=\"Sharpening\" value=\"0.3\"/>\r\n <Attr name=\"ChromaticAberration\" value=\"0\"/>\r\n \
<Attr name=\"SysSpec_ShadowMaps\" value=\"3\"/>\r\n <Attr name=\"SysSpec_TextureQuality\" value=\"4\"/>\r\n \
<Attr name=\"SysSpec_ObjectViewDistance\" value=\"3\"/>\r\n</Attributes>\r\n";

/// The file `user.cfg` of the game.
const USER_CFG: &str = "r_DisplayInfo = 0\nsys_MaxFPS = 60\nr_VSync = 0\ng_language = german_(germany)\n\
g_languageAudio = english\nsys_MaxIdleFPS = 60\n";

/// What the settings file of the data folder gets in addition to the base: the field of view measured by hand
/// and the start programs.
fn extra_settings() -> String {
    let program = |name: &str, file: &str, when: &str, wait: u32, end: bool| {
        format!(
            "{{\"an\": true, \"name\": \"{name}\", \"datei\": {file:?}, \"argumente\": \"\", \"wann\": \"{when}\", \"warten\": {wait}, \"beenden\": {end}}}"
        )
    };
    // The usual places of the two programs: the pictures show the paths, no program is started.
    let voice = r"C:\Program Files\VoiceAttack\VoiceAttack.exe";
    let tracker = r"C:\Program Files (x86)\NaturalPoint\TrackIR5\TrackIR5.exe";
    format!(
        ",\n  \"fov_mm_je_pixel\": 0.2331,\n  \"fov_pixelbreite\": 2560,\n  \"fov_abstand_mm\": 700,\n  \
         \"startprogramme\": [{}, {}]",
        program("VoiceAttack", voice, "spiel", 5, true),
        program("TrackIR", tracker, "launcher", 0, true)
    )
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("Ordner");
    }
    std::fs::write(path, text).expect("Datei");
}

/// `text` with the number after every `"geholt":` (the time a list was fetched, in Unix seconds, with or without a
/// blank after the colon) set to `time`.
fn with_fetch_time(text: &str, time: f64) -> String {
    const KEY: &str = "\"geholt\":";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(KEY) {
        let (head, tail) = rest.split_at(at + KEY.len());
        out.push_str(head);
        let blanks = tail.len() - tail.trim_start_matches(' ').len();
        let (blank, tail) = tail.split_at(blanks);
        out.push_str(blank);
        let number = tail.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | 'e' | 'E' | '+')));
        let (old, after) = tail.split_at(number.unwrap_or(tail.len()));
        // A value that is no number (null) stays as it is.
        if old.is_empty() {
            rest = tail;
            continue;
        }
        out.push_str(&format!("{time:.3}"));
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The root of the drive the tool runs from (`E:\` for a tool built on `E:`), never the system drive by itself.
pub fn own_drive_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().last().map(Path::to_path_buf).filter(|root| root.has_root())
}

/// The throwaway folder has one name: tests that make it run one after the other.
#[cfg(test)]
pub fn one_at_a_time() -> std::sync::MutexGuard<'static, ()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A throwaway folder that is removed when the value goes out of scope, also on an early return or a panic.
pub struct Scratch(PathBuf);

impl Scratch {
    /// A new folder `tmp\Beispiel` under the root of the drive the tool runs from (the pictures show
    /// paths, and a path in the home folder would show the name of the user), else the same name in the
    /// temporary folder. A folder left by an earlier process of that number is emptied first.
    pub fn new() -> Self {
        // A name without a number: the pictures show the path, and one tool process runs at a time.
        let name = "Beispiel".to_string();
        let in_root = own_drive_root().map(|root| root.join("tmp").join(&name));
        for dir in in_root.into_iter().chain([std::env::temp_dir().join(&name)]) {
            let _ = std::fs::remove_dir_all(&dir);
            if std::fs::create_dir_all(&dir).is_ok() {
                return Self(dir);
            }
        }
        panic!("no folder for the pictures");
    }
}

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Builds the installation. Gives the folder (removed when it is dropped) and the host that sees only it.
/// `settings` is the text of the settings file of the data folder, `market` a folder with the price lists of the
/// market (copied, read only).
pub fn build(settings: &str, market: Option<&Path>) -> (Scratch, Host) {
    let dir = Scratch::new();
    let game = dir.join("StarCitizen").join("LIVE");
    let data = dir.join("VerseKit");
    std::fs::create_dir_all(&data).expect("Datenordner");
    write(&game.join("Game.log"), &game_log());
    write(&game.join("user.cfg"), USER_CFG);
    write(
        &game.join("build_manifest.id"),
        "{\"Data\":{\"Branch\":\"sc-alpha-5.0.0\",\"RequestedP4ChangeNum\":\"13165946\"}}\n",
    );
    write(&game.join("USER/Client/0/Profiles/default/actionmaps.xml"), &actionmaps());
    // A copy of a real file `actionmaps.xml` (read only) takes the place of the made-up one when asked for: the
    // pictures made with it are for the eyes of its owner.
    if let Ok(from) = std::env::var("VERSEKIT_KARTE_ACTIONMAPS")
        && let Ok(bytes) = std::fs::read(&from)
    {
        std::fs::write(game.join("USER/Client/0/Profiles/default/actionmaps.xml"), bytes).expect("Datei");
    }
    write(&game.join("USER/Client/0/Profiles/default/attributes.xml"), ATTRIBUTES);
    // The texts of the game with one contract title that carries the blueprint mark of this tool, and the names
    // of the ships of the made-up fleet.
    for lang in ["english", "german_(germany)"] {
        write(&game.join("data/Localization").join(lang).join("global.ini"), GLOBAL_INI);
    }
    // Two kept logs of the same player: the accounts the page of the detection counts.
    for name in ["Game Build(9876543) 30 Oct 26 (20 11 02).log", "Game Build(9876543) 31 Oct 26 (19 40 17).log"] {
        write(
            &game.join("logbackups").join(name),
            &format!("<Legacy login response> [CIG-net] User Login Success - Handle[{}] - Time\n", player()),
        );
    }
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
    std::fs::File::options().write(true).open(game.join("Game.log")).expect("Log").set_modified(old).expect("Zeit");
    // The source of the game texts: the German translation of the Luftwerft, chosen, with a status that says when it
    // was fetched and looked at (today, so that the page says "heute").
    let base = settings.replace("\"inj_quelle\": \"deutsch\"", "\"inj_quelle\": \"luftwerft_de\"");
    let base = base.trim_end().trim_end_matches('}').trim_end();
    write(&data.join("einstellungen.json"), &format!("{base}{}\n}}\n", extra_settings()));
    write(&data.join("hangar.json"), HANGAR);
    let ship_names = if english() { SHIP_NAMES.replace("Nachtfalke", "Nighthawk") } else { SHIP_NAMES.to_string() };
    write(&data.join("asop.json"), &ship_names);
    let today = versekit_core::translation::today();
    write(
        &data.join(versekit_core::translation::NOTE_FILE),
        &format!(
            "{{\n \"luftwerft_de\": {{\n  \"kennung\": \"etag:ac5845-65e587186a901\",\n  \"stand\": \"{today} 13:33\",\n  \
             \"sprache\": \"german_(germany)\",\n  \"datum\": \"2026-10-22\",\n  \"geprueft\": \"{today} 13:41\",\n  \
             \"pruefung\": \"aktuell\"\n }}\n}}\n"
        ),
    );
    if let Some(market) = market {
        // The lists count as fetched two hours ago, as in a program that keeps them up to date.
        let fetched = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64() - 7200.0);
        for file in MARKET_FILES {
            match std::fs::read_to_string(market.join(file)) {
                // The lists count as those of the made-up game version, so no page calls their numbers old.
                Ok(text) => {
                    // Only the name of the game build: the versions a list states for its entries stay.
                    let text = with_fetch_time(&text, fetched)
                        .replace("4.10.3", "5.0.0")
                        .replace("sc-alpha-4.10.0", "sc-alpha-5.0.0");
                    write(&data.join(file), &text);
                }
                Err(e) => println!("Marktdatei {file} nicht kopiert: {e}"),
            }
        }
    }
    let (home, data, game) =
        (dir.to_string_lossy().into_owned(), data.to_string_lossy().into_owned(), game.to_string_lossy().into_owned());
    let host = Host::new(
        versekit_core::pypath::Flavor::native(),
        &[
            (ENV_HOME, &data),
            ("HOME", &home),
            ("USERPROFILE", &home),
            (ENV_NO_NET, "1"),
            (ENV_INSTALL_DIR, &game),
            (versekit_core::game_start::ENV_NO_PROCESS, "1"),
        ],
        &home,
    );
    (dir, host)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_throwaway_folder_lies_in_tmp_and_goes_with_its_guard() {
        let _one = super::one_at_a_time();
        let root = super::own_drive_root().expect("root");
        let dir = super::Scratch::new();
        let path = dir.to_path_buf();
        assert!(path.starts_with(root.join("tmp")) || path.starts_with(std::env::temp_dir()), "{}", path.display());
        assert!(path.is_dir());
        drop(dir);
        assert!(!path.exists());
    }

    #[test]
    fn the_throwaway_folders_lie_on_the_drive_of_the_tool() {
        let exe = std::env::current_exe().expect("exe");
        let root = super::own_drive_root().expect("root");
        assert!(exe.starts_with(&root), "{} not under {}", exe.display(), root.display());
        assert!(root.has_root() && root.parent().is_none(), "not a drive root: {}", root.display());
    }
}
