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

//! The decks whose size the player sets (Stream Deck Mobile, the virtual deck): which profile such a deck gets, and
//! the way from the profile of one size to the same page in the profile of another.
//!
//! The Stream Deck program asks the player before it installs a profile, and it asks at every switch to a profile it
//! does not have. So the plugin goes by itself only to a profile that was seen on that deck, and offers each other
//! one once.

use super::*;

/// How long the size of a deck must stay the same before the deck goes to another profile: the Stream Deck program
/// reports every size on the way.
pub const SIZE_SETTLED: Duration = Duration::from_secs(1);

/// How long the page a deck showed is kept for the profile offered after a change of the size: the player may answer
/// the question of the Stream Deck program late, but a profile installed another day opens on its own page.
pub const GOAL_KEPT: Duration = Duration::from_secs(300);

/// The field of the global settings with every profile seen on a deck, by device.
const SEEN_PROFILES: &str = "profil_da_groessen";

/// Whether a profile with these pages chooses them on selection pages.
pub(super) fn chooses(names: &[String]) -> bool {
    names.iter().any(|n| n.starts_with("Auswahl ") || n.ends_with(" menu"))
}

/// The first page of each page of the layout in a profile: its name and the number. A page of the layout takes
/// several pages, named after it with a number (`Flug`, `Flug 2`, …; where the pages are chosen `Flug (2)`, as
/// `Emotes 2` is a page of its own there); a name that is not the next number of the page before begins a new one.
fn first_pages(names: &[String]) -> Vec<(&str, usize)> {
    let chooses = chooses(names);
    let mut out: Vec<(&str, usize)> = Vec::new();
    for (at, name) in names.iter().enumerate() {
        let follows = out.last().is_some_and(|(base, first)| {
            let number = at - first + 1;
            *name == if chooses { format!("{base} ({number})") } else { format!("{base} {number}") }
        });
        if !follows {
            out.push((name, at));
        }
    }
    out
}

/// The page of a profile with the pages `to` that shows what page `at` of one with the pages `from` shows (both in
/// one language): the first of the same page of the layout.
pub fn same_page(from: &[String], at: usize, to: &[String]) -> Option<usize> {
    let (name, _) = first_pages(from).into_iter().rev().find(|(_, first)| *first <= at)?;
    first_pages(to).into_iter().find(|(other, _)| *other == name).map(|(_, first)| first)
}

/// What the global settings keep for a device whose profile `base` of an edition was offered: [`offer_mark`] for the
/// first profile of its kind, with the profile for another size.
pub fn size_mark(device: &str, kind: u64, base: &str, edition: u32) -> String {
    let mark = offer_mark(device, edition_for(base, edition));
    if profile_base(kind) == Some(base) { mark } else { format!("{mark}/{base}") }
}

/// The number of the page a key of the column of pages or a pager stands on, as the profile wrote it.
pub(super) fn page_of_key(settings: &Value) -> Option<u64> {
    // Written by the key of the area shown, and by the keys of a start page.
    if let Some(here) = settings[new_keys::SETTING_HERE].as_u64() {
        return Some(here);
    }
    if settings["aktiv"] != true || !settings[new_keys::SETTING_DOTS].is_u64() {
        return None;
    }
    Some(settings["seite_nr"].as_u64()? + settings[new_keys::SETTING_DOT].as_u64()?)
}

fn base_of(profile: &str, edition: u32) -> Option<&'static str> {
    crate::pack::profile_of(profile, edition).map(|(_, base, _)| base)
}

impl Device {
    /// The profile it gets (`streamdeck::profile_base_for`).
    pub fn base(&self) -> Option<&'static str> {
        streamdeck::profile_base_for(self.kind, self.size)
    }
}

impl Plugin {
    /// Whether the profile was seen on the device.
    pub(super) fn installed(&self, device: &str, profile: &str) -> bool {
        self.global["profil_da"][device] == profile
            || self.global[SEEN_PROFILES][device].as_array().is_some_and(|list| list.iter().any(|p| p == profile))
    }

    /// Keeps that the profile `profile` of the plugin is installed for `device`; the event that saves it.
    pub(super) fn remember_profile(&mut self, device: &str, profile: &str) -> Option<Value> {
        let sized = self.devices.iter().any(|d| d.id == device && streamdeck::resizable(d.kind));
        let mut changed = self.global["profil_da"][device] != profile;
        if changed {
            self.global["profil_da"][device] = json!(profile);
        }
        if sized {
            let mut list: Vec<String> = self.global[SEEN_PROFILES][device]
                .as_array()
                .map(|l| l.iter().filter_map(|p| p.as_str().map(String::from)).collect())
                .unwrap_or_default();
            if !list.iter().any(|p| p == profile) {
                // One of an older edition is no profile the plugin brings any more.
                list.retain(|p| self.profiles.contains(p));
                list.push(profile.to_string());
                self.global[SEEN_PROFILES][device] = json!(list);
                changed = true;
            }
        }
        changed.then(|| self.save_global())
    }

    /// Drops that the profile is installed for the device; the event that saves it.
    pub(super) fn forget_profile(&mut self, device: &str, profile: &str) -> Option<Value> {
        if !self.installed(device, profile) {
            return None;
        }
        if self.global["profil_da"][device] == profile
            && let Some(installed) = self.global["profil_da"].as_object_mut()
        {
            installed.remove(device);
        }
        if let Some(list) = self.global[SEEN_PROFILES][device].as_array_mut() {
            list.retain(|p| p != profile);
        }
        Some(self.save_global())
    }

    /// The profile for the device in the language of VerseKit; in the other one where only that was seen on a deck
    /// whose size the player sets.
    pub(super) fn fitting(&self, device: &Device) -> Option<String> {
        let base = device.base()?;
        let own = shipped_profile(base, self.lang(), self.edition);
        if streamdeck::resizable(device.kind) && !self.installed(&device.id, &own) {
            let other = if self.lang() == Lang::En { Lang::De } else { Lang::En };
            let other = shipped_profile(base, other, self.edition);
            if self.installed(&device.id, &other) {
                return Some(other);
            }
        }
        Some(own)
    }

    /// The profile known to be installed on the device: the fitting one, else the one seen last.
    pub(super) fn installed_here(&self, device: &Device) -> Option<String> {
        self.fitting(device)
            .filter(|profile| self.installed(&device.id, profile))
            .or_else(|| self.global["profil_da"][&device.id].as_str().map(String::from))
            .filter(|profile| self.profiles.contains(profile))
    }

    /// The profile of the plugin the device shows, as its keys name it.
    pub(super) fn shown_profile(&self, device: &Device) -> Option<String> {
        self.keys
            .values()
            .filter(|k| k.device == device.id)
            .filter_map(|k| crate::pack::packed_profile(k.settings["profil"].as_str()?, self.edition))
            .find(|profile| {
                crate::pack::profile_of(profile, self.edition).is_some_and(|(kind, ..)| kind == device.kind)
            })
    }

    /// The profile the switches of the plugin go to on the device: the shown one where the player sets the size, so
    /// a page is never looked for in another profile; without one shown an installed one, else the first of its kind
    /// where that fits. Every other device has one profile.
    pub(super) fn profile_here(&self, device: &Device) -> Option<String> {
        if !streamdeck::resizable(device.kind) {
            return self.fitting(device);
        }
        self.shown_profile(device)
            .or_else(|| self.installed_here(device))
            .or_else(|| self.fitting(device).filter(|_| device.base() == profile_base(device.kind)))
    }

    /// Whether the device shows the profile of another size although `profile`, the fitting one, is installed.
    pub(super) fn shows_other_size(&self, device: &Device, profile: &str) -> bool {
        streamdeck::resizable(device.kind)
            && base_of(profile, self.edition) == device.base()
            && self.shown_profile(device).is_some_and(|s| base_of(&s, self.edition) != device.base())
    }

    /// The device was connected or changed: takes its size over. Another size that asks for another profile starts the
    /// wait for the size to settle, as does every further one meanwhile.
    pub(super) fn take_size(&mut self, device: &Device) {
        let Some(size) = device.size.filter(|_| streamdeck::resizable(device.kind)) else { return };
        let Some(before) = self.sizes.insert(device.id.clone(), size) else { return };
        if before == size {
            return;
        }
        let other = streamdeck::profile_base_for(device.kind, Some(before)) != device.base();
        if other || self.resized.contains_key(&device.id) {
            self.resized.insert(device.id.clone(), self.now());
            self.page_goal.remove(&device.id);
        }
    }

    /// Is there a deck whose size changed and that can go on now or soon? Then [`Plugin::tick`] wants to be called.
    pub(super) fn sizes_due(&self) -> bool {
        self.resized.iter().any(|(id, at)| {
            self.devices.iter().find(|d| d.id == *id).is_some_and(|device| {
                self.now().saturating_duration_since(*at) < SIZE_SETTLED
                    || (!self.pressing() && self.size_goes_on(device))
            })
        })
    }

    /// Whether [`Plugin::follow_sizes`] brings the device with a settled size further now. Without VerseKit, while
    /// another deck is asked or on a profile of the player it does not: the deck waits without waking the plugin.
    fn size_goes_on(&self, device: &Device) -> bool {
        let (Some(profile), Some(base)) = (self.fitting(device), device.base()) else { return true };
        let marked = self.offered.contains(&size_mark(&device.id, device.kind, base, self.edition));
        if let Some(shown) = self.shown_profile(device)
            && (marked || base_of(&shown, self.edition) == Some(base) || self.installed(&device.id, &profile))
        {
            return true;
        }
        !marked
            && self.global_read
            && self.state.is_some()
            && self.missing.is_none()
            && self.offer_waiting.is_none()
            && self.profiles.contains(&shipped_profile(base, self.lang(), self.edition))
            && self.size_lets_offer(device)
    }

    /// Whether the profile of a deck may be offered now: not while its size changes, and after a change only where
    /// the deck shows a profile of the plugin or was never offered one: a player on a profile of their own is not
    /// asked.
    pub(super) fn size_lets_offer(&self, device: &Device) -> bool {
        let Some(at) = self.resized.get(&device.id) else { return true };
        // The profiles of the sizes can have editions of their own: each is looked up with its own mark.
        let offered = streamdeck::profile_bases(device.kind)
            .any(|base| self.offered.contains(&size_mark(&device.id, device.kind, base, self.edition)));
        self.now().saturating_duration_since(*at) >= SIZE_SETTLED && (!offered || self.shows_profile(&device.id))
    }

    /// The page of `profile` that shows what the device shows now, else its start page.
    fn page_for_size(&self, device: &Device, profile: &str) -> u64 {
        let empty = Vec::new();
        let to = self.pages.get(profile).unwrap_or(&empty);
        let shown = self.shown_profile(device);
        let at = self
            .keys
            .values()
            .filter(|k| k.device == device.id)
            .find_map(|k| page_of_key(&k.settings))
            .or_else(|| self.device_page.get(&device.id).copied());
        shown
            .zip(at)
            .and_then(|(shown, at)| self.page_from(&shown, at, profile))
            .or_else(|| self.start_page(to, self.game_reported()).map(|n| n as u64))
            .unwrap_or(0)
    }

    /// The page of the profile `to` for page `at` of the profile `from`; the names are compared in the language of
    /// `to`.
    fn page_from(&self, from: &str, at: u64, to: &str) -> Option<u64> {
        let (_, _, lang) = crate::pack::profile_of(to, self.edition)?;
        let from = shipped_profile(base_of(from, self.edition)?, lang, self.edition);
        let page = same_page(self.pages.get(&from)?, usize::try_from(at).ok()?, self.pages.get(to)?)?;
        Some(page as u64)
    }

    /// The offer of `profile` to a deck whose size changed: the page it is to show, kept until its keys appear.
    pub(super) fn offer_for_size(&mut self, device: &Device, profile: &str) -> Option<u64> {
        self.resized.remove(&device.id)?;
        self.shown_profile(device)?;
        let page = self.page_for_size(device, profile);
        self.page_goal.insert(device.id.clone(), (profile.to_string(), page, self.now()));
        Some(page)
    }

    /// A key of a profile installed after a change of the size appeared: the deck goes to the page it showed before,
    /// where it is not there already.
    pub(super) fn reach_goal(&mut self, device: &str, settings: &Value) -> Vec<Value> {
        let Some((profile, page, since)) = self.page_goal.get(device).cloned() else { return Vec::new() };
        if self.now().saturating_duration_since(since) > GOAL_KEPT {
            self.page_goal.remove(device);
            return Vec::new();
        }
        let named = settings["profil"].as_str().and_then(|p| crate::pack::packed_profile(p, self.edition));
        if named.as_ref() != Some(&profile) {
            return Vec::new();
        }
        self.entering.retain(|d| d != device);
        let Some(at) = page_of_key(settings) else { return Vec::new() };
        self.page_goal.remove(device);
        self.device_page.insert(device.to_string(), page);
        if at == page { Vec::new() } else { self.switch_page(device, &profile, page, false) }
    }

    /// The decks whose size settled: each goes to the same page of the profile that fits. One not seen on the deck yet
    /// is offered once; one the player was offered and did not install stays away.
    pub(super) fn follow_sizes(&mut self, verse: &mut dyn Verse) -> Vec<Value> {
        let now = self.now();
        let due: Vec<Device> = self
            .devices
            .iter()
            .filter(|d| self.resized.get(&d.id).is_some_and(|at| now.saturating_duration_since(*at) >= SIZE_SETTLED))
            .cloned()
            .collect();
        // A key held down would lose its release with its page.
        if due.is_empty() || self.pressing() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for device in due {
            let Some(profile) = self.fitting(&device) else {
                self.resized.remove(&device.id);
                out.push(note(&format!("Gerät {}: kein Profil passt in die Größe", device.id)));
                continue;
            };
            let Some(shown) = self.shown_profile(&device) else { continue };
            if base_of(&shown, self.edition) == device.base() {
                self.resized.remove(&device.id);
            } else if self.installed(&device.id, &profile) {
                self.resized.remove(&device.id);
                let page = self.page_for_size(&device, &profile);
                let switch = self.switch_page(&device.id, &profile, page, true);
                if switch.is_empty() {
                    continue;
                }
                // The way back from the page of a seat leads to its page in the new profile.
                if let Some(before) = self.page_before.remove(&device.id)
                    && let Some(before) = self.page_from(&shown, before, &profile)
                {
                    self.page_before.insert(device.id.clone(), before);
                }
                // The keys that come with it are no entry: no second switch to the first page.
                self.empty_since.insert(device.id.clone(), now);
                self.entering.retain(|d| *d != device.id);
                self.launch_sent.insert(device.id.clone(), profile.clone());
                // This switch is the question where the player removed the profile: no offer follows it.
                if let Some(base) = device.base() {
                    let mark = size_mark(&device.id, device.kind, base, self.edition);
                    if !self.offered.contains(&mark) {
                        self.offered.push(mark);
                        self.global["profil_angeboten"] = json!(self.offered);
                        out.push(self.save_global());
                    }
                }
                out.extend(switch);
                out.push(note(&format!("Neue Größe: {profile}, Seite {page}, auf Gerät {}", device.id)));
            } else if device
                .base()
                .is_some_and(|base| self.offered.contains(&size_mark(&device.id, device.kind, base, self.edition)))
            {
                self.resized.remove(&device.id);
                out.push(note(&format!("Neue Größe auf Gerät {}: {profile} ist nicht installiert", device.id)));
            }
        }
        out.extend(self.offer_profiles(verse));
        out
    }
}
