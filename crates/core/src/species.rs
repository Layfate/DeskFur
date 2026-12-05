//! The animals DeskFur can be.
//!
//! Every pet shares one rig, one set of animations and one renderer. A species is:
//! - an **art file** (`art/species/<id>.toml`) laid over the corgi's art: it only redraws the
//!   parts that differ (head, ears, muzzle, nose, face markings…);
//! - **traits**: the few things the renderer does differently (ear kind, mouth, whiskers, an
//!   accessory…);
//! - one or more built-in **coats** (skins, see [`crate::skin`]).

use std::sync::OnceLock;

use crate::art::{self, Art};
use crate::color::{rgb, Rgba};
use crate::geom::{pt, Pt};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Species {
    Corgi,
    Cat,
    Capybara,
    Hamster,
    Axolotl,
    Penguin,
    Panda,
    Bunny,
    Frog,
    Fox,
    Koala,
}

/// Menu order: the free pets first.
pub const ALL: [Species; 11] = [
    Species::Corgi,
    Species::Cat,
    Species::Capybara,
    Species::Hamster,
    Species::Axolotl,
    Species::Penguin,
    Species::Panda,
    Species::Bunny,
    Species::Frog,
    Species::Fox,
    Species::Koala,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ears {
    /// Ears standing on top of the head (`ear.*` parts).
    Standing,
    /// Axolotl gills: drawn with the ear parts, but low on the sides of the head.
    Gills,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Muzzle {
    None,
    /// The skin's belly colour (or a lighter body colour for coats without a face pattern).
    Belly,
    /// A darker snout (capybara).
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouth {
    /// "ω" smile, the tongue lolls out when happy.
    Dog,
    /// "ω" smile, only a small blep.
    Cat,
    /// One wide smile line (frog, axolotl, capybara).
    Wide,
    /// No mouth line: the beak is the nose part; an open mouth shows under it.
    Beak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whiskers {
    None,
    Dots,
    Lines,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accessory {
    /// A mandarin orange balanced on the head.
    Mandarin,
}

/// What the renderer does differently for a species.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traits {
    pub ears: Ears,
    /// Ear height multiplier on top of the skin's `ear_size`.
    pub ear_len: f32,
    /// Moves both ear bases outward (x) and down (y), in head units.
    pub ear_shift: Pt,
    /// Extra outward lean of the ears, radians.
    pub ear_tilt: f32,
    /// Draw the `ear.tuft` fur and the `ear.fur` line.
    pub ear_fur: bool,
    /// Eye centre (viewer-right eye) in head space.
    pub eye: Pt,
    /// Nose centre in head space (the mouth hangs from it).
    pub nose: Pt,
    pub muzzle: Muzzle,
    pub mouth: Mouth,
    /// Moves the mouth down from the nose (big noses).
    pub mouth_drop: f32,
    pub whiskers: Whiskers,
    pub accessory: Option<Accessory>,
    /// Headphone and website accent colour.
    pub accent: Rgba,
    /// The leg colour runs up over the shoulders (a panda's black shoulder band), so the
    /// front legs grow out of dark shoulders instead of starting under the head.
    pub shoulder_band: bool,
}

const BASE: Traits = Traits {
    ears: Ears::Standing,
    ear_len: 1.0,
    ear_shift: pt(0.0, 0.0),
    ear_tilt: 0.0,
    ear_fur: true,
    eye: pt(24.0, 8.0),
    nose: pt(0.0, 19.0),
    muzzle: Muzzle::Belly,
    mouth: Mouth::Dog,
    mouth_drop: 0.0,
    whiskers: Whiskers::Dots,
    accessory: None,
    accent: rgb(0xEB, 0xA6, 0x6B),
    shoulder_band: false,
};

impl Species {
    pub fn id(self) -> &'static str {
        match self {
            Species::Corgi => "corgi",
            Species::Cat => "cat",
            Species::Capybara => "capybara",
            Species::Hamster => "hamster",
            Species::Axolotl => "axolotl",
            Species::Penguin => "penguin",
            Species::Panda => "panda",
            Species::Bunny => "bunny",
            Species::Frog => "frog",
            Species::Fox => "fox",
            Species::Koala => "koala",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Species::Corgi => "Corgi",
            Species::Cat => "Cat",
            Species::Capybara => "Capybara",
            Species::Hamster => "Hamster",
            Species::Axolotl => "Axolotl",
            Species::Penguin => "Penguin",
            Species::Panda => "Panda",
            Species::Bunny => "Bunny",
            Species::Frog => "Frog",
            Species::Fox => "Fox",
            Species::Koala => "Koala",
        }
    }

    pub fn from_id(id: &str) -> Option<Species> {
        ALL.iter().copied().find(|s| s.id() == id)
    }

    /// Pets that need DeskFur Pro. Corgi, Cat and Capybara are free.
    pub fn pro(self) -> bool {
        !matches!(self, Species::Corgi | Species::Cat | Species::Capybara)
    }

    fn index(self) -> usize {
        ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    pub fn traits(self) -> Traits {
        match self {
            Species::Corgi => BASE,
            Species::Cat => Traits {
                ear_fur: true,
                mouth: Mouth::Cat,
                whiskers: Whiskers::Lines,
                accent: rgb(0x8F, 0xA8, 0xC8),
                ..BASE
            },
            Species::Capybara => Traits {
                ear_shift: pt(16.0, 4.0),
                ear_tilt: 0.3,
                ear_fur: false,
                eye: pt(29.0, -10.0),
                nose: pt(0.0, 8.0),
                muzzle: Muzzle::Dark,
                mouth: Mouth::Wide,
                mouth_drop: 14.0,
                whiskers: Whiskers::None,
                accessory: Some(Accessory::Mandarin),
                accent: rgb(0xF0, 0x9A, 0x3E),
                ..BASE
            },
            Species::Hamster => Traits {
                ear_shift: pt(12.0, 6.0),
                ear_tilt: 0.34,
                ear_fur: false,
                eye: pt(24.0, 9.0),
                nose: pt(0.0, 22.0),
                mouth: Mouth::Cat,
                whiskers: Whiskers::Lines,
                accent: rgb(0xE9, 0xA8, 0x63),
                ..BASE
            },
            Species::Axolotl => Traits {
                ears: Ears::Gills,
                ear_tilt: 0.62,
                ear_fur: false,
                eye: pt(28.0, 6.0),
                nose: pt(0.0, 18.0),
                muzzle: Muzzle::None,
                mouth: Mouth::Wide,
                whiskers: Whiskers::None,
                accent: rgb(0xE9, 0x8A, 0xAE),
                ..BASE
            },
            Species::Penguin => Traits {
                ears: Ears::None,
                eye: pt(21.0, 6.0),
                muzzle: Muzzle::None,
                mouth: Mouth::Beak,
                whiskers: Whiskers::None,
                accent: rgb(0x6F, 0xB7, 0xE0),
                ..BASE
            },
            Species::Panda => Traits {
                ear_shift: pt(8.0, 2.0),
                ear_tilt: 0.25,
                ear_fur: false,
                mouth: Mouth::Cat,
                whiskers: Whiskers::None,
                accent: rgb(0x8C, 0xC0, 0x84),
                shoulder_band: true,
                ..BASE
            },
            Species::Bunny => Traits {
                ear_len: 1.34,
                ear_shift: pt(-2.0, 0.0),
                ear_tilt: 0.24,
                ear_fur: false,
                mouth: Mouth::Cat,
                whiskers: Whiskers::Lines,
                accent: rgb(0xF2, 0xA7, 0xBC),
                ..BASE
            },
            Species::Frog => Traits {
                ears: Ears::None,
                eye: pt(29.0, -38.0),
                nose: pt(0.0, 2.0),
                muzzle: Muzzle::None,
                mouth: Mouth::Wide,
                whiskers: Whiskers::None,
                accent: rgb(0x7C, 0xB8, 0x5A),
                ..BASE
            },
            Species::Fox => Traits {
                eye: pt(24.0, 10.0),
                nose: pt(0.0, 22.0),
                whiskers: Whiskers::Dots,
                accent: rgb(0xE8, 0x82, 0x3A),
                ..BASE
            },
            Species::Koala => Traits {
                ear_shift: pt(14.0, 8.0),
                ear_tilt: 0.15,
                ear_fur: false,
                eye: pt(27.0, 6.0),
                muzzle: Muzzle::None,
                mouth: Mouth::Cat,
                mouth_drop: 4.0,
                whiskers: Whiskers::None,
                accent: rgb(0x9F, 0xB4, 0xC8),
                ..BASE
            },
        }
    }

    /// This species' drawing: the corgi art with the species file laid over it.
    pub fn art(self) -> &'static Art {
        static ARTS: [OnceLock<Art>; 11] = [const { OnceLock::new() }; 11];
        if self == Species::Corgi {
            return art::builtin();
        }
        ARTS[self.index()].get_or_init(|| {
            let text = art_source(self);
            art::parse_art_over(text, art::builtin()).unwrap_or_else(|e| panic!("art/species/{}.toml: {e}", self.id()))
        })
    }
}

/// The compiled-in art file of a species (empty for the corgi, whose art is the base).
pub fn art_source(s: Species) -> &'static str {
    match s {
        Species::Corgi => "",
        Species::Cat => include_str!("../../../art/species/cat.toml"),
        Species::Capybara => include_str!("../../../art/species/capybara.toml"),
        Species::Hamster => include_str!("../../../art/species/hamster.toml"),
        Species::Axolotl => include_str!("../../../art/species/axolotl.toml"),
        Species::Penguin => include_str!("../../../art/species/penguin.toml"),
        Species::Panda => include_str!("../../../art/species/panda.toml"),
        Species::Bunny => include_str!("../../../art/species/bunny.toml"),
        Species::Frog => include_str!("../../../art/species/frog.toml"),
        Species::Fox => include_str!("../../../art/species/fox.toml"),
        Species::Koala => include_str!("../../../art/species/koala.toml"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_species_art_parses() {
        for s in ALL {
            let art = s.art();
            assert!(!art.at("head", 0.0).outline().is_empty(), "{}", s.id());
        }
    }

    #[test]
    fn ids_round_trip() {
        for s in ALL {
            assert_eq!(Species::from_id(s.id()), Some(s));
        }
        assert_eq!(ALL.iter().filter(|s| !s.pro()).count(), 3);
    }
}
