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

//! The technical values a patch comparison needs beyond the caches of the pages: flight, thrust, fuel, crew and size
//! of the ships, ammunition of the weapons, quantum drives, flight controllers (blades), fuel tanks and mining
//! lasers. They go into areas of their own in a stand (`technik.…`), entries by class name, so that nothing but the
//! comparison reads them. The paths are those of erkul's patches where the value is the same, so that the field names
//! of the page apply.
//!
//! The values of a ship are those of its factory loadout: thrust, fuel burn and tank capacity are summed over the
//! parts, the flight values come from the flight controller, the quantum range from the tanks and the drive.

use std::collections::{BTreeMap, HashMap};

use p4kx_dataforge::{DataForge, Guid, RecordTree, StructValue, Value};
use versekit_core::stands::{Area, Entry, Leaf};

use crate::Localization;
use crate::catalog::starts_with_ignore_case;
use crate::fields::{Trees, class_name, component, integer, number, structs, structure, text};
use crate::item_values;
use crate::recipes::english;

/// What the names of these areas begin with.
pub(crate) const PREFIX: &str = "technik.";
pub(crate) const SHIPS: &str = "technik.schiffe";
pub(crate) const WEAPONS: &str = "technik.waffen";
pub(crate) const DRIVES: &str = "technik.quantenantriebe";
pub(crate) const BLADES: &str = "technik.blades";
pub(crate) const UTILITY: &str = "technik.utility";

const ITEM_PREFIX: &str = "libs/foundry/records/entities/scitem/";

/// The paths an entry may hold, without the places of the lists: only these are kept, so that the page has a name for
/// every field it can show (`feldnamen` of the language files).
const FIELDS: &[&str] = &[
    "name",
    "fuelPod.capacity",
    "mining.beams[].damagePerSecond.energy",
    "mining.beams[].damagePerSecond.physical",
    "mining.beams[].damagePerSecond.distortion",
    "mining.beams[].damagePerSecond.thermal",
    "mining.beams[].damagePerSecond.biochemical",
    "mining.beams[].damagePerSecond.stun",
    "params.afterburner.afterburnAccelMultiplierPositive.x",
    "params.afterburner.afterburnAccelMultiplierPositive.y",
    "params.afterburner.afterburnAccelMultiplierPositive.z",
    "params.afterburner.afterburnAccelMultiplierNegative.x",
    "params.afterburner.afterburnAccelMultiplierNegative.y",
    "params.afterburner.afterburnAccelMultiplierNegative.z",
    "params.afterburner.afterburnLinSpeedMultiplierPositive.x",
    "params.afterburner.afterburnLinSpeedMultiplierPositive.y",
    "params.afterburner.afterburnLinSpeedMultiplierPositive.z",
    "params.afterburner.afterburnLinSpeedMultiplierNegative.x",
    "params.afterburner.afterburnLinSpeedMultiplierNegative.y",
    "params.afterburner.afterburnLinSpeedMultiplierNegative.z",
    "params.afterburner.afterburnLinTimeToFullAccelerationMultiplier.x",
    "params.afterburner.afterburnLinTimeToFullAccelerationMultiplier.y",
    "params.afterburner.afterburnLinTimeToFullAccelerationMultiplier.z",
    "params.afterburner.afterburnAngAccelMultiplier.x",
    "params.afterburner.afterburnAngAccelMultiplier.y",
    "params.afterburner.afterburnAngAccelMultiplier.z",
    "params.afterburner.afterburnAngVelocityMultiplier.x",
    "params.afterburner.afterburnAngVelocityMultiplier.y",
    "params.afterburner.afterburnAngVelocityMultiplier.z",
    "params.afterburner.afterburnAngTimeToFullAccelerationMultiplier.x",
    "params.afterburner.afterburnAngTimeToFullAccelerationMultiplier.y",
    "params.afterburner.afterburnAngTimeToFullAccelerationMultiplier.z",
    "params.afterburner.afterburnerAngCapacitorScaling",
    "params.afterburner.afterburnerCapacitorThresholdRatio",
    "params.afterburner.afterburnerPreDelayTime",
    "params.afterburner.afterburnerRampUpTime",
    "params.afterburner.afterburnerRampDownTime",
    "params.afterburner.capacitorMax",
    "params.afterburner.capacitorRegenPerSec",
    "params.afterburner.capacitorRegenDelayAfterUse",
    "params.afterburner.capacitorAfterburnerIdleCost",
    "params.afterburner.capacitorAfterburnerLinearCost",
    "params.afterburner.capacitorAfterburnerAngularCost",
    "params.positiveLinearScale.x",
    "params.positiveLinearScale.y",
    "params.positiveLinearScale.z",
    "params.negativeLinearScale.x",
    "params.negativeLinearScale.y",
    "params.negativeLinearScale.z",
    "params.positiveAngularScale.x",
    "params.positiveAngularScale.y",
    "params.positiveAngularScale.z",
    "params.negativeAngularScale.x",
    "params.negativeAngularScale.y",
    "params.negativeAngularScale.z",
    "precomputed.flight.scm",
    "precomputed.flight.max",
    "precomputed.flight.boostForward",
    "precomputed.flight.boostBackward",
    "precomputed.flight.pitch",
    "precomputed.flight.yaw",
    "precomputed.flight.roll",
    "precomputed.flight.boostedPitch",
    "precomputed.flight.boostedYaw",
    "precomputed.flight.boostedRoll",
    "precomputed.thrust.total",
    "precomputed.thrust.main",
    "precomputed.thrust.retro",
    "precomputed.thrust.maneuver",
    "precomputed.thrust.vtol",
    "precomputed.thrust.other",
    "precomputed.fuel.burnPer10kN.main",
    "precomputed.fuel.burnPer10kN.retro",
    "precomputed.fuel.burnPer10kN.maneuver",
    "precomputed.fuel.burnPer10kN.vtol",
    "precomputed.fuel.burnPer10kN.other",
    "precomputed.fuel.usagePerSecond.main",
    "precomputed.fuel.usagePerSecond.retro",
    "precomputed.fuel.usagePerSecond.maneuver",
    "precomputed.fuel.usagePerSecond.vtol",
    "precomputed.fuel.usagePerSecond.other",
    "precomputed.fuel.hydrogenCapacity",
    "precomputed.fuel.quantumCapacity",
    "precomputed.quantum.tankPerRequirement",
    "qdrive.quantumFuelRequirement",
    "qdrive.params.driveSpeed",
    "qdrive.params.cooldownTime",
    "qdrive.params.spoolUpTime",
    "qdrive.params.stageOneAccelRate",
    "qdrive.params.stageTwoAccelRate",
    "qdrive.params.engageSpeed",
    "qdrive.params.interdictionEffectTime",
    "qdrive.params.calibrationRate",
    "qdrive.params.minCalibrationRequirement",
    "qdrive.params.maxCalibrationRequirement",
    "qdrive.params.calibrationProcessAngleLimit",
    "qdrive.params.calibrationWarningAngleLimit",
    "qdrive.params.calibrationDelayInSeconds",
    "qdrive.splineJumpParams.driveSpeed",
    "qdrive.splineJumpParams.cooldownTime",
    "qdrive.splineJumpParams.spoolUpTime",
    "qdrive.splineJumpParams.stageOneAccelRate",
    "qdrive.splineJumpParams.stageTwoAccelRate",
    "qdrive.splineJumpParams.engageSpeed",
    "qdrive.splineJumpParams.interdictionEffectTime",
    "qdrive.splineJumpParams.calibrationRate",
    "qdrive.splineJumpParams.minCalibrationRequirement",
    "qdrive.splineJumpParams.maxCalibrationRequirement",
    "qdrive.splineJumpParams.calibrationProcessAngleLimit",
    "qdrive.splineJumpParams.calibrationWarningAngleLimit",
    "qdrive.splineJumpParams.calibrationDelayInSeconds",
    "resource.states[].deltas[].consumption.perSecond",
    "resource.states[].deltas[].generation.perSecond",
    "resource.states[].deltas[].minimumConsumptionFraction",
    "vehicle.crewSize",
    "vehicle.dimensions.x",
    "vehicle.dimensions.y",
    "vehicle.dimensions.z",
    "weapon.ammo.speed",
    "weapon.ammo.lifetime",
    "weapon.ammo.penetration.base",
    "weapon.ammo.penetration.nearRadius",
    "weapon.ammo.penetration.farRadius",
    "weapon.ammo.pierceability.damageFalloffLevel1",
    "weapon.ammo.pierceability.damageFalloffLevel2",
    "weapon.ammo.pierceability.damageFalloffLevel3",
    "weapon.ammo.pierceability.maxPenetrationThickness",
    "weapon.ammo.damage.physical",
    "weapon.ammo.damage.energy",
    "weapon.ammo.damage.distortion",
    "weapon.ammo.damage.thermal",
    "weapon.ammo.damage.biochemical",
    "weapon.ammo.damage.stun",
    "weapon.ammo.explosion.minRadius",
    "weapon.ammo.explosion.maxRadius",
    "weapon.ammo.explosion.damage.physical",
    "weapon.ammo.explosion.damage.energy",
    "weapon.ammo.explosion.damage.distortion",
    "weapon.ammo.explosion.damage.thermal",
    "weapon.ammo.explosion.damage.biochemical",
    "weapon.ammo.explosion.damage.stun",
    "weapon.fireActions[].fireRate",
    "weapon.fireActions[].launchParams.damageMultiplier",
    "weapon.fireActions[].launchParams.pelletCount",
    "weapon.fireActions[].weaponAction.fireRate",
    "weapon.fireActions[].weaponAction.launchParams.damageMultiplier",
    "weapon.fireActions[].weaponAction.launchParams.pelletCount",
    "weapon.fireActions[].sequenceEntries[].weaponAction.fireRate",
    "weapon.fireActions[].sequenceEntries[].weaponAction.launchParams.damageMultiplier",
    "weapon.fireActions[].sequenceEntries[].weaponAction.launchParams.pelletCount",
    "weapon.fireActions[].maxChargeModifier.fireRate",
    "weapon.fireActions[].maxChargeModifier.damageMultiplier",
    "weapon.fireActions[].damagePerSecond.physical",
    "weapon.fireActions[].damagePerSecond.energy",
    "weapon.fireActions[].damagePerSecond.distortion",
    "weapon.fireActions[].damagePerSecond.thermal",
    "weapon.fireActions[].damagePerSecond.biochemical",
    "weapon.fireActions[].damagePerSecond.stun",
];

/// The path without the places of the lists: `deltas[2]` and `deltas[0]` are the same field.
fn generic(path: &str) -> String {
    path.chars()
        .fold((String::new(), false), |(mut out, inside), c| match c {
            '[' => {
                out.push(c);
                (out, true)
            }
            ']' => {
                out.push(c);
                (out, false)
            }
            _ => {
                if !inside {
                    out.push(c);
                }
                (out, inside)
            }
        })
        .0
}

/// The damage kinds under the names erkul gives them, and only the paths of [`FIELDS`].
fn listed(entry: Entry) -> Entry {
    entry
        .into_iter()
        .map(|(mut path, leaf)| {
            if let Some(at) = path.find(".Damage") {
                let kind = path[at + ".Damage".len()..].to_ascii_lowercase();
                path.truncate(at);
                path.push('.');
                path.push_str(&kind);
            }
            (path, leaf)
        })
        .filter(|(path, _)| FIELDS.contains(&generic(path).as_str()))
        .collect()
}

/// An amount of a resource in standard units; plain units (power) as they are written.
fn amount(per_second: Option<&StructValue<'_>>) -> Option<f64> {
    number(per_second, "standardResourceUnits")
        .or_else(|| number(per_second, "centiResourceUnits").map(|n| n / 100.0))
        .or_else(|| number(per_second, "milliResourceUnits").map(|n| n / 1_000.0))
        .or_else(|| number(per_second, "microResourceUnits").map(|n| n / 1_000_000.0))
        .or_else(|| number(per_second, "units"))
}

/// Fields that describe looks, sound or curves, left out of a block that is taken whole.
const NOT_A_VALUE: [&str; 7] = ["audio", "curve", "points", "signature", "vfx", "shader", "mapping"];

/// A ship and the identifiers of all parts of its factory loadout.
pub(crate) struct Ship {
    pub guid: String,
    pub parts: Vec<String>,
}

fn numeric(value: &Value<'_>) -> Option<Leaf> {
    Some(match *value {
        Value::Bool(b) => Leaf::Bool(b),
        Value::Int8(n) => Leaf::Int(n.into()),
        Value::Int16(n) => Leaf::Int(n.into()),
        Value::Int32(n) => Leaf::Int(n.into()),
        Value::Int64(n) => Leaf::Int(n),
        Value::UInt8(n) => Leaf::Int(n.into()),
        Value::UInt16(n) => Leaf::Int(n.into()),
        Value::UInt32(n) => Leaf::Int(n.into()),
        Value::UInt64(n) => Leaf::Int(i64::try_from(n).ok()?),
        // A 32-bit float as the shortest decimal that gives it back.
        Value::Single(x) if x.is_finite() => Leaf::number(x.to_string().parse().ok()?),
        Value::Double(x) if x.is_finite() => Leaf::number(x),
        _ => return None,
    })
}

/// All numbers and truth values below `block`, under `path`.
fn take_all(block: Option<&StructValue<'_>>, path: &str, into: &mut Entry) {
    let Some(block) = block else { return };
    for field in block.fields() {
        take(field.value(), &format!("{path}.{}", field.name()), into);
    }
}

fn take(value: &Value<'_>, path: &str, into: &mut Entry) {
    let low = path.to_ascii_lowercase();
    if NOT_A_VALUE.iter().any(|word| low.contains(word)) {
        return;
    }
    match value {
        Value::Struct(inner) => take_all(Some(inner), path, into),
        Value::Array(items) => {
            items.iter().enumerate().for_each(|(i, item)| take(item, &format!("{path}[{i}]"), into));
        }
        other => {
            if let Some(leaf) = numeric(other) {
                into.insert(path.to_string(), leaf);
            }
        }
    }
}

/// Every field called `wanted` below `value`, under its own path.
fn take_named(value: &Value<'_>, path: &str, wanted: &str, into: &mut Entry) {
    match value {
        Value::Struct(inner) => {
            for field in inner.fields() {
                let below = format!("{path}.{}", field.name());
                if field.name() == wanted {
                    take(field.value(), &below, into);
                } else {
                    take_named(field.value(), &below, wanted, into);
                }
            }
        }
        Value::Array(items) => {
            items.iter().enumerate().for_each(|(i, item)| take_named(item, &format!("{path}[{i}]"), wanted, into));
        }
        _ => {}
    }
}

fn put(into: &mut Entry, path: &str, value: Option<f64>) {
    if let Some(value) = value {
        into.insert(path.to_string(), Leaf::number(value));
    }
}

/// A sum or product without the noise of the order it was made in.
fn rounded(value: f64) -> f64 {
    format!("{value:.9e}").parse().unwrap_or(value)
}

/// A capacity in SCU, in whichever unit the record writes it.
fn scu(capacity: Option<&StructValue<'_>>) -> Option<f64> {
    number(capacity, "standardCargoUnits")
        .or_else(|| number(capacity, "centiSCU").map(|n| n / 100.0))
        .or_else(|| number(capacity, "microSCU").map(|n| n / 1_000_000.0))
}

/// What a part adds to the values of its ship.
#[derive(Clone, Debug, Default)]
struct Part {
    /// `main`, `retro`, `maneuver` or `vtol`, with thrust in newtons and fuel per second and 10 kN.
    thruster: Option<(String, f64, f64)>,
    hydrogen: f64,
    quantum: f64,
    /// Quantum fuel a drive needs for a gigametre.
    drive: Option<f64>,
    flight: Entry,
}

fn definition<'t, 'f>(tree: &'t RecordTree<'f>) -> Option<&'t StructValue<'f>> {
    structure(component(tree, "SAttachableComponentParams"), "AttachDef")
}

fn flight_of(tree: &RecordTree<'_>) -> Entry {
    let mut out = Entry::new();
    let Some(ifcs) = component(tree, "IFCSParams") else { return out };
    for (path, field) in [
        ("precomputed.flight.scm", "scmSpeed"),
        ("precomputed.flight.max", "maxSpeed"),
        ("precomputed.flight.boostForward", "boostSpeedForward"),
        ("precomputed.flight.boostBackward", "boostSpeedBackward"),
    ] {
        put(&mut out, path, number(Some(ifcs), field));
    }
    // The turn rates of the ship; `speedProfile.angularVelocity` holds the same placeholder on every controller.
    let turn = structure(Some(ifcs), "maxAngularVelocity");
    let boost = structure(structure(Some(ifcs), "afterburnerNew"), "afterburnAngVelocityMultiplier");
    for (name, boosted, axis) in
        [("pitch", "boostedPitch", "x"), ("roll", "boostedRoll", "y"), ("yaw", "boostedYaw", "z")]
    {
        let Some(speed) = number(turn, axis) else { continue };
        put(&mut out, &format!("precomputed.flight.{name}"), Some(speed));
        let more = number(boost, axis).map(|factor| rounded(speed * factor));
        put(&mut out, &format!("precomputed.flight.{boosted}"), more);
    }
    out
}

fn part_of(tree: &RecordTree<'_>) -> Part {
    let mut part = Part { flight: flight_of(tree), ..Part::default() };
    if let Some(thruster) = component(tree, "SCItemThrusterParams") {
        let thrust = number(Some(thruster), "thrustCapacity").unwrap_or(0.0);
        let burn =
            number(structure(Some(thruster), "fuelBurnRatePer10KNewtonRN"), "standardResourceUnits").unwrap_or(0.0);
        let kind = text(Some(thruster), "thrusterType").unwrap_or_default().to_ascii_lowercase();
        let kind = match kind.as_str() {
            "main" | "retro" | "maneuver" | "vtol" => kind,
            _ => "other".to_string(),
        };
        part.thruster = Some((kind, thrust, burn));
    }
    let capacity = scu(structure(component(tree, "ResourceContainer"), "capacity")).unwrap_or(0.0);
    match text(definition(tree), "Type") {
        Some("FuelTank") => part.hydrogen = capacity,
        Some("QuantumFuelTank") => part.quantum = capacity,
        _ => {}
    }
    part.drive = number(component(tree, "SCItemQuantumDriveParams"), "quantumFuelRequirement").filter(|n| *n > 0.0);
    part
}

/// The values the parts of a loadout give a ship.
fn from_parts<'a>(parts: impl Iterator<Item = &'a Part>, into: &mut Entry) {
    let mut thrust: BTreeMap<&str, (f64, f64, f64)> = BTreeMap::new();
    let (mut hydrogen, mut quantum, mut drive) = (0.0, 0.0, None);
    let mut flight_taken = false;
    for part in parts {
        if let Some((kind, newtons, burn)) = &part.thruster {
            let sum = thrust.entry(kind.as_str()).or_default();
            sum.0 += newtons;
            sum.1 += newtons / 10_000.0 * burn;
            sum.2 = f64::max(sum.2, *burn);
        }
        hydrogen += part.hydrogen;
        quantum += part.quantum;
        drive = drive.or(part.drive);
        if !flight_taken && !part.flight.is_empty() {
            into.extend(part.flight.clone());
            flight_taken = true;
        }
    }
    if !thrust.is_empty() {
        let total: f64 = thrust.values().map(|sum| sum.0).sum();
        put(into, "precomputed.thrust.total", Some(rounded(total)));
        for (kind, (newtons, usage, burn)) in &thrust {
            put(into, &format!("precomputed.thrust.{kind}"), Some(rounded(*newtons)));
            put(into, &format!("precomputed.fuel.usagePerSecond.{kind}"), Some(rounded(*usage)));
            // The highest of the kind; erkul's `burnRate` is made another way, so it has another name.
            put(into, &format!("precomputed.fuel.burnPer10kN.{kind}"), Some(*burn));
        }
    }
    if hydrogen > 0.0 {
        put(into, "precomputed.fuel.hydrogenCapacity", Some(rounded(hydrogen)));
    }
    if quantum > 0.0 {
        put(into, "precomputed.fuel.quantumCapacity", Some(rounded(quantum)));
        // A number that moves with the tank or the drive; it is not the range the game shows.
        put(into, "precomputed.quantum.tankPerRequirement", drive.map(|per| rounded(quantum / per)));
    }
}

fn named(tree: &RecordTree<'_>, texts: &Localization) -> Entry {
    let mut entry = Entry::new();
    let localization = structure(definition(tree), "Localization");
    if let Some(name) = english(localization, "Name", texts) {
        entry.insert("name".to_string(), Leaf::Text(name));
    }
    entry
}

fn ship_entry(tree: &RecordTree<'_>, texts: &Localization) -> Entry {
    let mut entry = named(tree, texts);
    let vehicle = component(tree, "VehicleComponentParams");
    if let Some(crew) = integer(vehicle, "crewSize") {
        entry.insert("vehicle.crewSize".to_string(), Leaf::Int(crew));
    }
    let size = structure(vehicle, "maxBoundingBoxSize");
    for axis in ["x", "y", "z"] {
        put(&mut entry, &format!("vehicle.dimensions.{axis}"), number(size, axis));
    }
    entry
}

/// The flows of the resource states: what a part takes and gives.
fn resources(tree: &RecordTree<'_>, into: &mut Entry) {
    let params = component(tree, "ItemResourceComponentParams");
    for (state, values) in structs(params, "states").enumerate() {
        for (delta, flow) in structs(Some(values), "deltas").enumerate() {
            let path = format!("resource.states[{state}].deltas[{delta}]");
            for side in ["consumption", "generation"] {
                let per_second = structure(structure(Some(flow), side), "resourceAmountPerSecond");
                put(into, &format!("{path}.{side}.perSecond"), amount(per_second));
            }
            let least = number(Some(flow), "minimumConsumptionFraction");
            put(into, &format!("{path}.minimumConsumptionFraction"), least);
        }
    }
}

fn weapon_entry<'f>(tree: &RecordTree<'f>, trees: &mut Trees<'f, '_>, entry: &mut Entry) {
    if let Some(actions) = component(tree, "SCItemWeaponComponentParams").and_then(|p| p.field("fireActions")) {
        take_named(actions, "weapon.fireActions", "fireRate", entry);
        take_named(actions, "weapon.fireActions", "pelletCount", entry);
        take_named(actions, "weapon.fireActions", "damageMultiplier", entry);
        take_named(actions, "weapon.fireActions", "damagePerSecond", entry);
    }
    let Some(ammo) = item_values::ammo_record(tree, trees) else { return };
    let root = Some(ammo.root());
    put(entry, "weapon.ammo.speed", number(root, "speed"));
    put(entry, "weapon.ammo.lifetime", number(root, "lifetime"));
    let projectile = structure(root, "projectileParams");
    let penetration = structure(projectile, "penetrationParams");
    put(entry, "weapon.ammo.penetration.base", number(penetration, "basePenetrationDistance"));
    put(entry, "weapon.ammo.penetration.nearRadius", number(penetration, "nearRadius"));
    put(entry, "weapon.ammo.penetration.farRadius", number(penetration, "farRadius"));
    let damage = |into: &mut Entry, path: &str, info: Option<&StructValue<'_>>| {
        for kind in ["Physical", "Energy", "Distortion", "Thermal", "Biochemical", "Stun"] {
            let value = number(info, &format!("Damage{kind}"));
            put(into, &format!("{path}.{}", kind.to_ascii_lowercase()), value);
        }
    };
    damage(entry, "weapon.ammo.damage", structure(projectile, "damage"));
    take_all(structure(projectile, "pierceabilityParams"), "weapon.ammo.pierceability", entry);
    let explosion = structure(structure(projectile, "detonationParams"), "explosionParams");
    put(entry, "weapon.ammo.explosion.minRadius", number(explosion, "minRadius"));
    put(entry, "weapon.ammo.explosion.maxRadius", number(explosion, "maxRadius"));
    damage(entry, "weapon.ammo.explosion.damage", structure(explosion, "damage"));
}

/// The area an item belongs to and its values; `None` for an item of no watched kind.
fn item_entry<'f>(
    tree: &RecordTree<'f>,
    trees: &mut Trees<'f, '_>,
    texts: &Localization,
) -> Option<(&'static str, Entry)> {
    let area = match text(definition(tree), "Type")? {
        "WeaponGun" => WEAPONS,
        "QuantumDrive" => DRIVES,
        "FlightController" => BLADES,
        "ExternalFuelTank" | "FuelTank" | "QuantumFuelTank" | "WeaponMining" => UTILITY,
        _ => return None,
    };
    let mut entry = named(tree, texts);
    match area {
        WEAPONS => weapon_entry(tree, trees, &mut entry),
        DRIVES => {
            let drive = component(tree, "SCItemQuantumDriveParams");
            take_all(structure(drive, "params"), "qdrive.params", &mut entry);
            take_all(structure(drive, "splineJumpParams"), "qdrive.splineJumpParams", &mut entry);
            put(&mut entry, "qdrive.quantumFuelRequirement", number(drive, "quantumFuelRequirement"));
            resources(tree, &mut entry);
        }
        BLADES => {
            let ifcs = component(tree, "IFCSParams");
            let data = structure(ifcs, "accelerationData");
            for block in ["positiveLinearScale", "negativeLinearScale", "positiveAngularScale", "negativeAngularScale"]
            {
                take_all(structure(data, block), &format!("params.{block}"), &mut entry);
            }
            take_all(structure(ifcs, "afterburnerNew"), "params.afterburner", &mut entry);
            entry.extend(flight_of(tree));
            resources(tree, &mut entry);
        }
        _ => {
            let capacity = scu(structure(component(tree, "ResourceContainer"), "capacity"));
            put(&mut entry, "fuelPod.capacity", capacity);
            if let Some(actions) = component(tree, "SCItemWeaponComponentParams").and_then(|p| p.field("fireActions")) {
                take_named(actions, "mining.beams", "damagePerSecond", &mut entry);
            }
            resources(tree, &mut entry);
        }
    }
    Some((area, entry))
}

/// The areas of the technical values. `ships` are the ships with their factory loadouts.
pub(crate) fn read(forge: &DataForge<'_>, texts: &Localization, ships: &[Ship]) -> BTreeMap<String, Area> {
    let mut trees = Trees::new(forge);
    let mut areas: BTreeMap<String, Area> =
        [SHIPS, WEAPONS, DRIVES, BLADES, UTILITY].iter().map(|name| ((*name).to_string(), Area::default())).collect();
    let mut add = |area: &str, key: String, entry: Entry| {
        if let Some(area) = areas.get_mut(area) {
            area.entries.insert(key, listed(entry));
        }
    };
    for record in forge.records() {
        let (Ok(kind), Ok(path)) = (record.type_name(), record.record_path()) else { continue };
        if kind != "EntityClassDefinition" || !starts_with_ignore_case(path, ITEM_PREFIX) {
            continue;
        }
        let Some(tree) = trees.once(record.guid()) else { continue };
        if let Some((area, entry)) = item_entry(&tree, &mut trees, texts) {
            add(area, class_name(&tree).to_ascii_lowercase(), entry);
        }
    }
    let mut parts: HashMap<Guid, Part> = HashMap::new();
    for ship in ships {
        let Ok(guid) = ship.guid.parse::<Guid>() else { continue };
        let Some(tree) = trees.once(guid) else { continue };
        let fitted: Vec<Guid> = ship.parts.iter().filter_map(|part| part.parse().ok()).collect();
        for part in &fitted {
            if !parts.contains_key(part) {
                let read = trees.once(*part).map(|tree| part_of(&tree)).unwrap_or_default();
                parts.insert(*part, read);
            }
        }
        let mut entry = ship_entry(&tree, texts);
        from_parts(fitted.iter().filter_map(|part| parts.get(part)), &mut entry);
        add(SHIPS, class_name(&tree).to_ascii_lowercase(), entry);
    }
    areas.retain(|_, area| !area.entries.is_empty());
    areas
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(entry: &Entry, path: &str) -> Option<f64> {
        match entry.get(path) {
            Some(Leaf::Num(bits)) => Some(f64::from_bits(*bits)),
            _ => None,
        }
    }

    fn thruster(kind: &str, newtons: f64, burn: f64) -> Part {
        Part { thruster: Some((kind.to_string(), newtons, burn)), ..Part::default() }
    }

    #[test]
    fn the_parts_of_a_loadout_add_up_to_thrust_fuel_and_quantum_range() {
        let parts = [
            thruster("main", 200_000.0, 2e-6),
            thruster("main", 200_000.0, 2e-6),
            thruster("retro", 50_000.0, 4e-6),
            Part { hydrogen: 1.5, ..Part::default() },
            Part { quantum: 0.6, ..Part::default() },
            Part { drive: Some(0.005), ..Part::default() },
        ];
        let mut entry = Entry::new();
        from_parts(parts.iter(), &mut entry);
        assert_eq!(value(&entry, "precomputed.thrust.main"), Some(400_000.0));
        assert_eq!(value(&entry, "precomputed.thrust.total"), Some(450_000.0));
        assert_eq!(value(&entry, "precomputed.fuel.burnPer10kN.main"), Some(2e-6));
        assert_eq!(value(&entry, "precomputed.fuel.usagePerSecond.main"), Some(8e-5));
        assert_eq!(value(&entry, "precomputed.fuel.hydrogenCapacity"), Some(1.5));
        assert_eq!(value(&entry, "precomputed.quantum.tankPerRequirement"), Some(120.0));
        assert_eq!(listed(entry.clone()), entry, "every value of a ship is on the list");
    }

    #[test]
    fn only_listed_paths_stay_and_the_damage_kinds_take_the_names_of_erkul() {
        let entry: Entry =
            ["mining.beams[0].damagePerSecond.DamageEnergy", "weapon.fireActions[2].fireRate", "qdrive.params.new"]
                .iter()
                .map(|path| ((*path).to_string(), Leaf::Int(1)))
                .collect();
        let kept: Vec<String> = listed(entry).into_keys().collect();
        assert_eq!(kept, ["mining.beams[0].damagePerSecond.energy", "weapon.fireActions[2].fireRate"]);
    }

    #[test]
    fn every_listed_path_has_a_name_in_both_languages() {
        for (language, file) in [
            ("de", include_str!("../../versekit-core/lang/de.json")),
            ("en", include_str!("../../versekit-core/lang/en.json")),
        ] {
            let root: serde_json::Value = serde_json::from_str(file).unwrap();
            let missing: Vec<&&str> =
                FIELDS.iter().filter(|path| root["feldnamen"][**path].as_str().is_none_or(str::is_empty)).collect();
            assert!(missing.is_empty(), "no field name in {language}.json: {missing:?}");
        }
    }

    #[test]
    fn a_loadout_without_the_parts_gives_no_values() {
        let mut entry = Entry::new();
        from_parts([Part::default()].iter(), &mut entry);
        assert!(entry.is_empty());
    }
}
