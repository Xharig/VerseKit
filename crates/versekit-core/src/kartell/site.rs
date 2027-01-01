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

//! The address of the website. It is fixed in the program and follows its version: a finished version speaks to the
//! real website only, a pre-release and the test build ([`edition::developer_build`]) to the test system only. No
//! setting and no variable changes it.
//!
//! | Build | Player's own data | Copy of the data (`--daten`) |
//! |---|---|---|
//! | finished version | real website | locked |
//! | pre-release | test system | test system |
//! | test build | locked | test system |

use crate::edition;
use crate::paths::Paths;
use crate::testmode;
use crate::version;

/// One of the two systems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Real,
    Test,
}

impl Site {
    /// The host, which every address the website sends must lie on.
    pub const fn host(self) -> &'static str {
        match self {
            Site::Real => "das-kartell.org",
            Site::Test => "das-kartell.support",
        }
    }

    /// The address every path of the contract hangs on.
    pub const fn api(self) -> &'static str {
        match self {
            Site::Real => "https://das-kartell.org/api/versekit/v1",
            Site::Test => "https://das-kartell.support/api/versekit/v1",
        }
    }

    /// The page of the website where the member makes a token and ends it.
    pub const fn page(self) -> &'static str {
        match self {
            Site::Real => "https://das-kartell.org/hangar-view-verse-kit-connections/",
            Site::Test => "https://das-kartell.support/hangar-view-verse-kit-connections/",
        }
    }

    /// The name of the token in the secret store; each system has its own.
    pub const fn secret(self) -> &'static str {
        match self {
            Site::Real => REAL_SECRET,
            Site::Test => TEST_SECRET,
        }
    }
}

/// The token of the real website in the secret store.
pub const REAL_SECRET: &str = "kartell-token";
/// The token of the test system in the secret store.
pub const TEST_SECRET: &str = "kartell-test-token";

/// Whether this program may speak to the website, and to which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Open(Site),
    /// A finished version on a copy of the data: what it sent would count as the player's own.
    LockedCopy,
    /// The test build on the player's own data: the ships of the test system must not get into them.
    LockedReal,
}

impl Access {
    /// The site, also of a locked program: what the page names.
    pub const fn site(self) -> Site {
        match self {
            Access::Open(site) => site,
            Access::LockedCopy => Site::Real,
            Access::LockedReal => Site::Test,
        }
    }

    pub const fn open(self) -> bool {
        matches!(self, Access::Open(_))
    }
}

/// What kind of program asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    Finished,
    PreRelease,
    /// The test build.
    Developer,
}

impl Build {
    /// The build that calls itself `version`.
    pub fn of(developer: bool, version: &str) -> Build {
        match (developer, version::is_prerelease(version)) {
            (true, _) => Build::Developer,
            (false, true) => Build::PreRelease,
            (false, false) => Build::Finished,
        }
    }
}

/// The access of a build on its data ([module](self)).
pub const fn access_of(build: Build, on_copy: bool) -> Access {
    match (build, on_copy) {
        (Build::Finished, false) => Access::Open(Site::Real),
        (Build::Finished, true) => Access::LockedCopy,
        (Build::PreRelease, _) | (Build::Developer, true) => Access::Open(Site::Test),
        (Build::Developer, false) => Access::LockedReal,
    }
}

/// The access of this program on `paths`.
pub fn access(paths: &Paths) -> Access {
    access_of(Build::of(edition::developer_build(), edition::VERSION), testmode::on_copy(paths))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_finished_version_reaches_the_real_website_and_it_never_the_test_system() {
        for (developer, version, on_copy, want) in [
            (false, "5.15.0", false, Access::Open(Site::Real)),
            (false, "5.15.0", true, Access::LockedCopy),
            (false, "5.15.0-rc1", false, Access::Open(Site::Test)),
            (false, "5.15.0-rc1", true, Access::Open(Site::Test)),
            (true, "5.15.0", true, Access::Open(Site::Test)),
            (true, "5.15.0", false, Access::LockedReal),
            (true, "5.15.0-rc1", false, Access::LockedReal),
        ] {
            assert_eq!(access_of(Build::of(developer, version), on_copy), want, "{developer} {version} {on_copy}");
        }
        assert!(!Access::LockedCopy.open() && !Access::LockedReal.open());
    }

    #[test]
    fn each_system_has_its_own_address_and_its_own_secret() {
        assert_eq!(Site::Real.api(), "https://das-kartell.org/api/versekit/v1");
        assert_eq!(Site::Test.api(), "https://das-kartell.support/api/versekit/v1");
        assert_ne!(Site::Real.secret(), Site::Test.secret());
        for site in [Site::Real, Site::Test] {
            assert!(site.api().starts_with(&format!("https://{}/", site.host())));
            assert!(site.page().starts_with(&format!("https://{}/", site.host())));
            assert_ne!(site.secret(), crate::basetool::secrets::REFRESH_SECRET);
        }
    }
}
