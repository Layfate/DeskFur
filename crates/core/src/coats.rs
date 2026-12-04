//! The default coat (built-in skin) of every species other than the corgi.
//!
//! Each starts from the corgi skin and changes colours and shape numbers; the species' art and
//! traits (see [`crate::species`]) do the rest. Templates of these are written to `skins/` by
//! the `export_skins` example.

use crate::color::{rgb, Rgba};
use crate::geom::pt;
use crate::skin::{blob, corgi, patch, Chest, FacePattern, Palette, Shape, Skin, Space, TailStyle};
use crate::species::Species;

/// Colours of a coat, in a compact order (see [`Palette`] for what each one paints).
struct Colors {
    body: Rgba,
    shade: Rgba,
    belly: Rgba,
    legs: Rgba,
    paws: Rgba,
    pads: Rgba,
    ear_outer: Rgba,
    ear_inner: Rgba,
    nose: Rgba,
    mouth: Rgba,
    tail: Rgba,
    tail_tip: Rgba,
    outline: Rgba,
    blush: Rgba,
    markings: Rgba,
}

fn coat(species: Species, c: Colors, shape: Shape) -> Skin {
    let mut s = corgi();
    s.name = species.name().into();
    s.species = species;
    s.palette = Palette {
        body: c.body,
        body_shade: Some(c.shade),
        belly: c.belly,
        legs: c.legs,
        paws: c.paws,
        pads: c.pads,
        ear_outer: c.ear_outer,
        ear_inner: c.ear_inner,
        nose: c.nose,
        mouth: c.mouth,
        tongue: rgb(0xFF, 0x8C, 0xA3),
        tail: c.tail,
        tail_tip: c.tail_tip,
        outline: c.outline,
        blush: c.blush,
        markings: c.markings,
        iris: None,
    };
    s.shape = shape;
    s
}

/// Shape numbers shared by most species; each coat changes a few.
fn shape() -> Shape {
    Shape {
        body_width: 1.15,
        leg_length: 0.58,
        head_scale: 1.13,
        muzzle_length: 0.85,
        ear_size: 1.0,
        ear_spread: 0.3,
        ear_pointiness: 0.66,
        eye_size: 1.3,
        eye_lid: 0.0,
        eye_slant: 0.0,
        cheek_fluff: 0.0,
        butt_fluff: 1.15,
        tail_style: TailStyle::Stub,
        tail_length: 0.5,
        face: FacePattern::Blaze,
        chest: Chest::Bib,
        brows: false,
        sock_length: 0.0,
    }
}

/// Tuxedo cat: charcoal with a white muzzle, chest and socks, and a long slim tail.
pub fn cat() -> Skin {
    let body = rgb(0x55, 0x50, 0x4C);
    let white = rgb(0xFB, 0xF7, 0xF1);
    coat(
        Species::Cat,
        Colors {
            body,
            shade: rgb(0x48, 0x43, 0x40),
            belly: white,
            legs: body,
            paws: white,
            pads: rgb(0xF2, 0xA0, 0xAE),
            ear_outer: rgb(0x50, 0x4B, 0x47),
            ear_inner: rgb(0xF3, 0xB3, 0xBE),
            nose: rgb(0xEF, 0x8F, 0xA0),
            mouth: rgb(0x3D, 0x2B, 0x27),
            tail: body,
            tail_tip: white,
            outline: rgb(0x2B, 0x21, 0x1D),
            blush: rgb(0xFF, 0x9A, 0xA8),
            markings: rgb(0x3A, 0x35, 0x32),
        },
        Shape {
            body_width: 1.05,
            muzzle_length: 0.6,
            ear_size: 0.95,
            ear_spread: 0.36,
            eye_size: 1.36,
            cheek_fluff: 0.5,
            butt_fluff: 1.05,
            tail_style: TailStyle::Thin,
            tail_length: 1.0,
            sock_length: 0.55,
            ..shape()
        },
    )
}

/// Capybara: warm brown, tiny ears, a big blunt snout and sleepy eyes.
pub fn capybara() -> Skin {
    let body = rgb(0xB5, 0x83, 0x5A);
    coat(
        Species::Capybara,
        Colors {
            body,
            shade: rgb(0xA2, 0x70, 0x49),
            belly: rgb(0xC9, 0x9D, 0x76),
            legs: body,
            paws: rgb(0x9A, 0x6A, 0x44),
            pads: rgb(0x7E, 0x52, 0x36),
            ear_outer: rgb(0xA4, 0x74, 0x4D),
            ear_inner: rgb(0x7E, 0x52, 0x36),
            nose: rgb(0x3B, 0x26, 0x18),
            mouth: rgb(0x4A, 0x2E, 0x1E),
            tail: body,
            tail_tip: body,
            outline: rgb(0x4A, 0x2C, 0x1A),
            blush: rgb(0xF2, 0x9A, 0x86),
            markings: rgb(0x8C, 0x5E, 0x3C),
        },
        Shape {
            body_width: 1.25,
            leg_length: 0.55,
            muzzle_length: 1.0,
            ear_size: 0.6,
            ear_spread: 0.3,
            eye_size: 0.9,
            eye_lid: 0.0,
            butt_fluff: 1.2,
            tail_length: 0.3,
            face: FacePattern::None,
            chest: Chest::None,
            ..shape()
        },
    )
}

/// Golden hamster: white face and belly, puffy cheeks.
pub fn hamster() -> Skin {
    coat(
        Species::Hamster,
        Colors {
            body: rgb(0xED, 0xAA, 0x62),
            shade: rgb(0xE0, 0x9A, 0x50),
            belly: rgb(0xFF, 0xF7, 0xEC),
            legs: rgb(0xFF, 0xF1, 0xE0),
            paws: rgb(0xFF, 0xE3, 0xD6),
            pads: rgb(0xF4, 0xA5, 0xAE),
            ear_outer: rgb(0xE8, 0xA0, 0x60),
            ear_inner: rgb(0xF6, 0xB8, 0xB5),
            nose: rgb(0xEC, 0x8E, 0x9C),
            mouth: rgb(0x5A, 0x35, 0x24),
            tail: rgb(0xED, 0xAA, 0x62),
            tail_tip: rgb(0xFF, 0xF7, 0xEC),
            outline: rgb(0x5C, 0x3A, 0x1E),
            blush: rgb(0xFF, 0x9A, 0x8F),
            markings: rgb(0xC9, 0x83, 0x40),
        },
        Shape {
            body_width: 1.3,
            leg_length: 0.5,
            head_scale: 1.15,
            muzzle_length: 0.7,
            ear_size: 0.6,
            ear_spread: 0.2,
            eye_size: 1.4,
            cheek_fluff: 1.0,
            butt_fluff: 1.35,
            tail_length: 0.3,
            ..shape()
        },
    )
}

/// Pink axolotl with frilly gills and a forever smile.
pub fn axolotl() -> Skin {
    let body = rgb(0xFF, 0xC4, 0xD6);
    coat(
        Species::Axolotl,
        Colors {
            body,
            shade: rgb(0xF6, 0xAE, 0xC6),
            belly: rgb(0xFF, 0xE6, 0xEE),
            legs: body,
            paws: body,
            pads: rgb(0xF2, 0x9D, 0xB8),
            ear_outer: rgb(0xFF, 0x8C, 0xB4),
            ear_inner: rgb(0xE5, 0x57, 0x8C),
            nose: rgb(0xA8, 0x50, 0x6E),
            mouth: rgb(0x7A, 0x2F, 0x4A),
            tail: body,
            tail_tip: rgb(0xFF, 0xD6, 0xE3),
            outline: rgb(0x6B, 0x2E, 0x45),
            blush: rgb(0xFF, 0x86, 0xAC),
            markings: rgb(0xD9, 0x72, 0x8F),
        },
        Shape {
            body_width: 1.1,
            leg_length: 0.55,
            head_scale: 1.15,
            ear_size: 1.2,
            ear_spread: 0.0,
            eye_size: 1.32,
            butt_fluff: 1.0,
            tail_style: TailStyle::Plume,
            tail_length: 0.9,
            face: FacePattern::None,
            ..shape()
        },
    )
}

/// Penguin: navy black with a white heart-shaped face and an orange beak.
pub fn penguin() -> Skin {
    let body = rgb(0x34, 0x3A, 0x46);
    coat(
        Species::Penguin,
        Colors {
            body,
            shade: rgb(0x2B, 0x30, 0x3A),
            belly: rgb(0xFB, 0xF8, 0xF2),
            legs: body,
            paws: body,
            pads: body,
            ear_outer: body,
            ear_inner: body,
            nose: rgb(0xF5, 0xA2, 0x3C),
            mouth: rgb(0x8A, 0x4A, 0x12),
            tail: body,
            tail_tip: body,
            outline: rgb(0x1E, 0x21, 0x28),
            blush: rgb(0xFF, 0x9A, 0xA0),
            markings: rgb(0x23, 0x27, 0x2F),
        },
        Shape { leg_length: 0.5, eye_size: 1.15, butt_fluff: 1.1, tail_length: 0.4, ..shape() },
    )
}

/// Panda: white with black ears, arms and eye patches.
pub fn panda() -> Skin {
    let black = rgb(0x2E, 0x2D, 0x31);
    coat(
        Species::Panda,
        Colors {
            body: rgb(0xFA, 0xF8, 0xF3),
            shade: rgb(0xEA, 0xE6, 0xDE),
            belly: rgb(0xFF, 0xFF, 0xFF),
            legs: black,
            paws: black,
            pads: rgb(0x57, 0x54, 0x5C),
            ear_outer: black,
            ear_inner: rgb(0x45, 0x43, 0x4A),
            nose: rgb(0x2A, 0x29, 0x2D),
            mouth: rgb(0x2A, 0x29, 0x2D),
            tail: rgb(0xFA, 0xF8, 0xF3),
            tail_tip: rgb(0xFA, 0xF8, 0xF3),
            outline: rgb(0x2A, 0x26, 0x29),
            blush: rgb(0xFF, 0xA0, 0xA8),
            markings: black,
        },
        Shape {
            body_width: 1.25,
            leg_length: 0.6,
            head_scale: 1.15,
            ear_size: 0.64,
            ear_spread: 0.2,
            eye_size: 1.1,
            cheek_fluff: 0.4,
            butt_fluff: 1.25,
            tail_length: 0.45,
            face: FacePattern::None,
            chest: Chest::None,
            ..shape()
        },
    )
}

/// Cream bunny with long ears and a cotton tail.
pub fn bunny() -> Skin {
    let body = rgb(0xF6, 0xEA, 0xDB);
    let white = rgb(0xFF, 0xFD, 0xF8);
    coat(
        Species::Bunny,
        Colors {
            body,
            shade: rgb(0xEA, 0xDB, 0xC9),
            belly: white,
            legs: body,
            paws: white,
            pads: rgb(0xF5, 0xAE, 0xBB),
            ear_outer: rgb(0xF1, 0xE2, 0xD0),
            ear_inner: rgb(0xF7, 0xB9, 0xC4),
            nose: rgb(0xEE, 0x8F, 0xA4),
            mouth: rgb(0x5C, 0x3D, 0x33),
            tail: white,
            tail_tip: white,
            outline: rgb(0x6A, 0x4B, 0x3C),
            blush: rgb(0xFF, 0x9F, 0xAE),
            markings: rgb(0xD9, 0xC3, 0xAB),
        },
        Shape {
            body_width: 1.05,
            ear_size: 1.0,
            ear_spread: 0.12,
            eye_size: 1.3,
            cheek_fluff: 0.6,
            butt_fluff: 1.2,
            tail_length: 0.6,
            chest: Chest::Ruff,
            sock_length: 0.4,
            ..shape()
        },
    )
}

/// Leaf-green frog with eyes on top of its head.
pub fn frog() -> Skin {
    let body = rgb(0x8F, 0xC6, 0x6D);
    coat(
        Species::Frog,
        Colors {
            body,
            shade: rgb(0x7D, 0xB6, 0x5C),
            belly: rgb(0xEE, 0xF5, 0xCF),
            legs: body,
            paws: body,
            pads: rgb(0xB9, 0xDC, 0x8F),
            ear_outer: body,
            ear_inner: body,
            nose: rgb(0x3E, 0x5A, 0x2A),
            mouth: rgb(0x3E, 0x4A, 0x22),
            tail: body,
            tail_tip: body,
            outline: rgb(0x34, 0x51, 0x2A),
            blush: rgb(0xFF, 0x8F, 0xA6),
            markings: rgb(0x6F, 0xA5, 0x52),
        },
        Shape {
            body_width: 1.2,
            leg_length: 0.55,
            head_scale: 1.16,
            eye_size: 1.36,
            butt_fluff: 1.1,
            tail_style: TailStyle::None,
            ..shape()
        },
    )
}

/// Red fox: white mask, black socks and ear tips, big white-tipped tail.
pub fn fox() -> Skin {
    let body = rgb(0xEC, 0x8A, 0x3F);
    let dark = rgb(0x3A, 0x2B, 0x26);
    coat(
        Species::Fox,
        Colors {
            body,
            shade: rgb(0xDC, 0x76, 0x30),
            belly: rgb(0xFF, 0xF5, 0xE9),
            legs: body,
            paws: dark,
            pads: rgb(0x5A, 0x46, 0x40),
            ear_outer: rgb(0xE5, 0x82, 0x36),
            ear_inner: rgb(0xFF, 0xF1, 0xE2),
            nose: rgb(0x2E, 0x21, 0x1C),
            mouth: rgb(0x3E, 0x2A, 0x22),
            tail: body,
            tail_tip: rgb(0xFF, 0xF5, 0xE9),
            outline: rgb(0x57, 0x30, 0x1A),
            blush: rgb(0xFF, 0x8F, 0x8F),
            markings: dark,
        },
        Shape {
            body_width: 1.05,
            leg_length: 0.65,
            muzzle_length: 1.0,
            ear_size: 1.02,
            ear_spread: 0.32,
            eye_size: 1.4,
            eye_slant: 0.04,
            cheek_fluff: 1.3,
            tail_style: TailStyle::Plume,
            tail_length: 1.2,
            chest: Chest::Ruff,
            sock_length: 0.75,
            ..shape()
        },
    )
}

/// Grey koala with huge fluffy ears and a big dark nose.
pub fn koala() -> Skin {
    let body = rgb(0xA7, 0xAC, 0xB3);
    coat(
        Species::Koala,
        Colors {
            body,
            shade: rgb(0x96, 0x9C, 0xA4),
            belly: rgb(0xF1, 0xEF, 0xEB),
            legs: body,
            paws: rgb(0x8E, 0x94, 0x9C),
            pads: rgb(0x6C, 0x71, 0x79),
            ear_outer: rgb(0xA1, 0xA6, 0xAD),
            ear_inner: rgb(0xF4, 0xF2, 0xEE),
            nose: rgb(0x36, 0x32, 0x3A),
            mouth: rgb(0x36, 0x32, 0x3A),
            tail: body,
            tail_tip: body,
            outline: rgb(0x3E, 0x3D, 0x45),
            blush: rgb(0xFF, 0x9F, 0xAA),
            markings: rgb(0x7E, 0x84, 0x8C),
        },
        Shape {
            body_width: 1.2,
            head_scale: 1.15,
            ear_size: 1.08,
            ear_spread: 0.35,
            eye_size: 1.3,
            cheek_fluff: 0.8,
            butt_fluff: 1.25,
            tail_length: 0.3,
            ..shape()
        },
    )
}

// ---------------------------------------------------------------------------------------------
// Extra coats: four more for every species, so each pet has five (like the corgi).
// ---------------------------------------------------------------------------------------------

/// Another coat of a species: its default coat, renamed and recoloured.
fn variant(base: fn() -> Skin, name: &str, f: impl FnOnce(&mut Palette)) -> Skin {
    let mut s = base();
    s.name = name.into();
    f(&mut s.palette);
    s
}

/// Sets the main fur colour everywhere it shows: body, legs, tail and the ear backs.
fn fur(p: &mut Palette, body: Rgba, shade: Rgba) {
    p.body = body;
    p.body_shade = Some(shade);
    p.legs = body;
    p.tail = body;
    p.ear_outer = shade;
}

// ---- cat ----

pub fn cat_orange() -> Skin {
    let mut s = variant(cat, "Orange Tabby Cat", |p| {
        fur(p, rgb(0xF2, 0xA5, 0x5A), rgb(0xE5, 0x93, 0x46));
        p.belly = rgb(0xFF, 0xF4, 0xE4);
        p.paws = rgb(0xFF, 0xF4, 0xE4);
        p.tail_tip = rgb(0xE0, 0x86, 0x3A);
        p.outline = rgb(0x6E, 0x3B, 0x18);
        p.mouth = rgb(0x5A, 0x32, 0x1E);
        p.markings = rgb(0xD9, 0x7A, 0x30);
    });
    let stripe = rgb(0xD9, 0x7A, 0x30);
    // Three forehead stripes and a couple across the back.
    s.marks = vec![
        patch(Space::Head, stripe, blob(pt(0.0, -36.0), 3.2, 9.0, 0.0, 0.0, 0.0)),
        patch(Space::Head, stripe, blob(pt(-11.0, -34.0), 2.8, 7.5, -0.25, 0.0, 0.0)),
        patch(Space::Head, stripe, blob(pt(11.0, -34.0), 2.8, 7.5, 0.25, 0.0, 0.0)),
        patch(Space::Body, stripe.fade(0.8), blob(pt(-30.0, -120.0), 6.0, 22.0, 0.35, 0.1, 1.0)),
        patch(Space::Body, stripe.fade(0.8), blob(pt(30.0, -120.0), 6.0, 22.0, -0.35, 0.1, 2.0)),
    ];
    s
}

pub fn cat_black() -> Skin {
    variant(cat, "Black Cat", |p| {
        let black = rgb(0x34, 0x30, 0x35);
        fur(p, black, rgb(0x2A, 0x27, 0x2B));
        p.belly = black;
        p.paws = black;
        p.tail_tip = black;
        p.pads = rgb(0x5A, 0x50, 0x58);
        p.ear_inner = rgb(0xC9, 0x8E, 0x9C);
        // A dusty-rose nose and a light mouth line, or they vanish into the black fur.
        p.nose = rgb(0xB0, 0x7A, 0x88);
        p.mouth = rgb(0xC9, 0xA4, 0xAE);
        p.outline = rgb(0x1A, 0x16, 0x1A);
        p.markings = rgb(0x26, 0x23, 0x27);
        p.iris = Some(rgb(0xE8, 0xB8, 0x30));
    })
}

pub fn cat_siamese() -> Skin {
    variant(cat, "Siamese Cat", |p| {
        let cream = rgb(0xF5, 0xEA, 0xDA);
        let point = rgb(0x6A, 0x4E, 0x42);
        p.body = cream;
        p.body_shade = Some(rgb(0xEA, 0xDB, 0xC6));
        p.belly = rgb(0xFF, 0xF8, 0xEE);
        p.legs = cream;
        p.paws = point;
        p.pads = rgb(0x8A, 0x6A, 0x5E);
        p.ear_outer = point;
        p.ear_inner = rgb(0xB0, 0x86, 0x7A);
        p.nose = rgb(0x5A, 0x40, 0x36);
        p.tail = point;
        p.tail_tip = point;
        p.outline = rgb(0x4A, 0x36, 0x2E);
        p.markings = point;
        p.iris = Some(rgb(0x4F, 0xA8, 0xE8));
    })
}

pub fn cat_calico() -> Skin {
    let orange = rgb(0xEE, 0x9E, 0x55);
    let black = rgb(0x45, 0x3E, 0x40);
    let mut s = variant(cat, "Calico Cat", |p| {
        let white = rgb(0xFB, 0xF7, 0xF1);
        fur(p, white, rgb(0xEE, 0xE8, 0xE0));
        p.ear_outer = orange;
        p.paws = white;
        p.tail = black;
        p.tail_tip = orange;
        p.outline = rgb(0x4A, 0x3A, 0x34);
        p.markings = black;
    });
    s.marks = vec![
        // An orange patch over one eye and a black one over the other side of the crown.
        patch(Space::Head, orange, blob(pt(-30.0, -18.0), 22.0, 18.0, 0.3, 0.12, 1.0)),
        patch(Space::Head, black, blob(pt(32.0, -32.0), 18.0, 13.0, -0.4, 0.12, 2.0)),
        // Patches on the back.
        patch(Space::Body, orange, blob(pt(-40.0, -110.0), 24.0, 30.0, 0.3, 0.14, 3.0)),
        patch(Space::Body, black, blob(pt(42.0, -70.0), 20.0, 16.0, -0.5, 0.14, 4.0)),
    ];
    s
}

// ---- capybara ----

pub fn capybara_honey() -> Skin {
    variant(capybara, "Honey Capybara", |p| {
        fur(p, rgb(0xD6, 0xA4, 0x6C), rgb(0xC7, 0x93, 0x5B));
        p.belly = rgb(0xE6, 0xC0, 0x92);
        p.paws = rgb(0xBA, 0x88, 0x55);
        p.tail_tip = p.body;
        p.ear_inner = rgb(0x9C, 0x6C, 0x45);
        p.markings = rgb(0xB0, 0x7D, 0x4A);
    })
}

pub fn capybara_cocoa() -> Skin {
    variant(capybara, "Cocoa Capybara", |p| {
        fur(p, rgb(0x86, 0x5E, 0x44), rgb(0x76, 0x50, 0x38));
        p.belly = rgb(0x9C, 0x74, 0x58);
        p.paws = rgb(0x6A, 0x47, 0x32);
        p.tail_tip = p.body;
        p.pads = rgb(0x55, 0x38, 0x26);
        p.ear_inner = rgb(0x5E, 0x3E, 0x2A);
        p.nose = rgb(0x2A, 0x1A, 0x10);
        p.outline = rgb(0x3A, 0x22, 0x14);
        p.markings = rgb(0x66, 0x44, 0x2E);
    })
}

pub fn capybara_cream() -> Skin {
    variant(capybara, "Cream Capybara", |p| {
        fur(p, rgb(0xEE, 0xDC, 0xC2), rgb(0xE2, 0xCC, 0xAE));
        p.belly = rgb(0xF8, 0xEC, 0xDA);
        p.paws = rgb(0xDA, 0xC0, 0x9E);
        p.tail_tip = p.body;
        p.pads = rgb(0xC9, 0xA4, 0x84);
        p.ear_inner = rgb(0xE8, 0xAE, 0xA0);
        p.nose = rgb(0x8A, 0x5E, 0x48);
        p.mouth = rgb(0x7A, 0x52, 0x3E);
        p.outline = rgb(0x7A, 0x5A, 0x40);
        p.markings = rgb(0xD6, 0xBA, 0x94);
    })
}

pub fn capybara_smoky() -> Skin {
    variant(capybara, "Smoky Capybara", |p| {
        fur(p, rgb(0x9E, 0x93, 0x8A), rgb(0x8E, 0x83, 0x7A));
        p.belly = rgb(0xB4, 0xAA, 0xA0);
        p.paws = rgb(0x84, 0x78, 0x6E);
        p.tail_tip = p.body;
        p.pads = rgb(0x66, 0x5C, 0x54);
        p.ear_inner = rgb(0x70, 0x64, 0x5C);
        p.nose = rgb(0x30, 0x2A, 0x26);
        p.mouth = rgb(0x3E, 0x34, 0x2E);
        p.outline = rgb(0x40, 0x38, 0x32);
        p.markings = rgb(0x7A, 0x6F, 0x66);
    })
}

// ---- hamster ----

pub fn hamster_cream() -> Skin {
    variant(hamster, "Cream Hamster", |p| {
        let body = rgb(0xF7, 0xDB, 0xB4);
        p.body = body;
        p.body_shade = Some(rgb(0xEE, 0xCC, 0xA0));
        p.ear_outer = rgb(0xF0, 0xC8, 0x9A);
        p.tail = body;
        p.outline = rgb(0x7A, 0x56, 0x38);
        p.markings = rgb(0xE6, 0xBC, 0x88);
    })
}

pub fn hamster_winter() -> Skin {
    variant(hamster, "Winter White Hamster", |p| {
        let body = rgb(0xC4, 0xC6, 0xCC);
        p.body = body;
        p.body_shade = Some(rgb(0xB4, 0xB7, 0xBE));
        p.ear_outer = rgb(0xB0, 0xB2, 0xBA);
        p.tail = body;
        p.outline = rgb(0x50, 0x52, 0x5C);
        p.mouth = rgb(0x4A, 0x40, 0x44);
        p.markings = rgb(0x7E, 0x82, 0x8E);
    })
}

pub fn hamster_bear() -> Skin {
    variant(hamster, "Black Bear Hamster", |p| {
        let body = rgb(0x4A, 0x43, 0x44);
        p.body = body;
        p.body_shade = Some(rgb(0x3E, 0x38, 0x39));
        p.ear_outer = rgb(0x42, 0x3B, 0x3C);
        p.ear_inner = rgb(0xC0, 0x8E, 0x96);
        p.tail = body;
        p.outline = rgb(0x24, 0x1F, 0x20);
        p.mouth = rgb(0x3A, 0x2A, 0x2A);
        p.markings = rgb(0x33, 0x2D, 0x2E);
    })
}

pub fn hamster_cinnamon() -> Skin {
    variant(hamster, "Cinnamon Hamster", |p| {
        let body = rgb(0xD9, 0x8A, 0x5E);
        p.body = body;
        p.body_shade = Some(rgb(0xCA, 0x7A, 0x4F));
        p.ear_outer = rgb(0xCE, 0x80, 0x55);
        p.tail = body;
        p.outline = rgb(0x62, 0x34, 0x1E);
        p.markings = rgb(0xB8, 0x68, 0x3E);
        p.iris = Some(rgb(0xC0, 0x40, 0x48));
    })
}

// ---- axolotl ----

pub fn axolotl_leucistic() -> Skin {
    variant(axolotl, "Leucistic Axolotl", |p| {
        fur(p, rgb(0xFB, 0xF4, 0xF0), rgb(0xF1, 0xE4, 0xE0));
        p.belly = rgb(0xFF, 0xFB, 0xF8);
        p.paws = p.body;
        p.ear_outer = rgb(0xF2, 0x6E, 0x94);
        p.ear_inner = rgb(0xD8, 0x45, 0x76);
        p.tail_tip = rgb(0xFF, 0xF8, 0xF6);
        p.outline = rgb(0x7A, 0x4E, 0x58);
        p.markings = rgb(0xE8, 0xC6, 0xCC);
    })
}

pub fn axolotl_golden() -> Skin {
    variant(axolotl, "Golden Axolotl", |p| {
        fur(p, rgb(0xF6, 0xD6, 0x82), rgb(0xEE, 0xC6, 0x6C));
        p.belly = rgb(0xFF, 0xF0, 0xC8);
        p.paws = p.body;
        p.pads = rgb(0xE8, 0xB8, 0x5C);
        p.ear_outer = rgb(0xFF, 0xA4, 0x7A);
        p.ear_inner = rgb(0xF0, 0x7A, 0x5A);
        p.nose = rgb(0xB0, 0x78, 0x40);
        p.mouth = rgb(0x8A, 0x52, 0x2A);
        p.tail_tip = rgb(0xFF, 0xE6, 0xA8);
        p.outline = rgb(0x7A, 0x52, 0x22);
        p.blush = rgb(0xFF, 0x9A, 0x7A);
        p.markings = rgb(0xE0, 0xAE, 0x52);
    })
}

pub fn axolotl_wild() -> Skin {
    variant(axolotl, "Wild Axolotl", |p| {
        fur(p, rgb(0x7E, 0x7A, 0x66), rgb(0x6E, 0x6A, 0x58));
        p.belly = rgb(0x9C, 0x98, 0x84);
        p.paws = p.body;
        p.pads = rgb(0x5E, 0x5A, 0x4A);
        p.ear_outer = rgb(0x8C, 0x6A, 0x8A);
        p.ear_inner = rgb(0x6E, 0x4E, 0x70);
        p.nose = rgb(0x3A, 0x36, 0x2C);
        p.mouth = rgb(0x30, 0x2C, 0x24);
        p.tail_tip = rgb(0x8E, 0x8A, 0x76);
        p.outline = rgb(0x34, 0x32, 0x28);
        p.markings = rgb(0x5A, 0x56, 0x46);
    })
}

pub fn axolotl_blue() -> Skin {
    variant(axolotl, "Blue Axolotl", |p| {
        fur(p, rgb(0x9C, 0xB4, 0xE6), rgb(0x8A, 0xA2, 0xD8));
        p.belly = rgb(0xD6, 0xE2, 0xF8);
        p.paws = p.body;
        p.pads = rgb(0x7A, 0x90, 0xC8);
        p.ear_outer = rgb(0xB8, 0x8C, 0xE6);
        p.ear_inner = rgb(0x8E, 0x5C, 0xC8);
        p.nose = rgb(0x4A, 0x52, 0x8A);
        p.mouth = rgb(0x3A, 0x3E, 0x70);
        p.tail_tip = rgb(0xC0, 0xD2, 0xF4);
        p.outline = rgb(0x3A, 0x44, 0x7A);
        p.blush = rgb(0xF0, 0x9A, 0xC8);
        p.markings = rgb(0x76, 0x8C, 0xC8);
    })
}

// ---- penguin ----

/// Penguins are one colour all over apart from the white front.
fn penguin_coat(name: &str, body: Rgba, shade: Rgba, beak: Rgba, outline: Rgba) -> Skin {
    variant(penguin, name, |p| {
        p.body = body;
        p.body_shade = Some(shade);
        p.legs = body;
        p.paws = body;
        p.pads = body;
        p.ear_outer = body;
        p.ear_inner = body;
        p.tail = body;
        p.tail_tip = body;
        p.nose = beak;
        p.mouth = beak.mix(rgb(0x40, 0x20, 0x10), 0.55);
        p.outline = outline;
        p.markings = shade;
    })
}

pub fn penguin_blue() -> Skin {
    penguin_coat("Little Blue Penguin", rgb(0x5E, 0x84, 0xB4), rgb(0x50, 0x74, 0xA2), rgb(0x4A, 0x44, 0x48), rgb(0x2A, 0x3A, 0x52))
}

pub fn penguin_chick() -> Skin {
    penguin_coat("Penguin Chick", rgb(0xA6, 0xA6, 0xAE), rgb(0x96, 0x96, 0x9E), rgb(0x3E, 0x3A, 0x3E), rgb(0x48, 0x48, 0x50))
}

pub fn penguin_rockhopper() -> Skin {
    let mut s =
        penguin_coat("Rockhopper Penguin", rgb(0x30, 0x33, 0x3A), rgb(0x27, 0x2A, 0x30), rgb(0xE8, 0x50, 0x32), rgb(0x18, 0x1A, 0x1E));
    // Spiky yellow eyebrows sweeping up and out.
    let gold = rgb(0xFA, 0xD2, 0x3C);
    s.marks = vec![
        patch(Space::Head, gold, blob(pt(-26.0, -24.0), 13.0, 2.8, 0.42, 0.0, 0.0)),
        patch(Space::Head, gold, blob(pt(26.0, -24.0), 13.0, 2.8, -0.42, 0.0, 0.0)),
    ];
    s.palette.iris = Some(rgb(0xC8, 0x3A, 0x30));
    s
}

pub fn penguin_emperor() -> Skin {
    let mut s =
        penguin_coat("Emperor Penguin", rgb(0x3A, 0x40, 0x52), rgb(0x30, 0x35, 0x45), rgb(0xF7, 0xB8, 0x3A), rgb(0x1E, 0x22, 0x2C));
    // Golden cheek patches.
    let gold = rgb(0xF9, 0xC6, 0x4A);
    s.marks = vec![
        patch(Space::Head, gold, blob(pt(-46.0, -4.0), 7.0, 12.0, 0.35, 0.0, 0.0)),
        patch(Space::Head, gold, blob(pt(46.0, -4.0), 7.0, 12.0, -0.35, 0.0, 0.0)),
    ];
    s
}

// ---- panda ----

/// Pandas: a pale body and one dark colour for ears, arms, legs and eye patches.
fn panda_coat(name: &str, light: Rgba, light_shade: Rgba, dark: Rgba, outline: Rgba) -> Skin {
    variant(panda, name, |p| {
        p.body = light;
        p.body_shade = Some(light_shade);
        p.tail = light;
        p.tail_tip = light;
        p.legs = dark;
        p.paws = dark;
        p.pads = dark.mix(rgb(0xFF, 0xFF, 0xFF), 0.2);
        p.ear_outer = dark;
        p.ear_inner = dark.mix(rgb(0xFF, 0xFF, 0xFF), 0.12);
        p.nose = dark.mix(rgb(0, 0, 0), 0.25);
        p.mouth = p.nose;
        p.outline = outline;
        p.markings = dark;
    })
}

pub fn panda_brown() -> Skin {
    panda_coat("Brown Panda", rgb(0xF6, 0xEE, 0xE2), rgb(0xE8, 0xDC, 0xCC), rgb(0x7A, 0x56, 0x42), rgb(0x4A, 0x34, 0x28))
}

pub fn panda_sakura() -> Skin {
    panda_coat("Sakura Panda", rgb(0xFF, 0xF4, 0xF6), rgb(0xF6, 0xE2, 0xE8), rgb(0xE8, 0x86, 0xA6), rgb(0x8A, 0x4A, 0x5E))
}

pub fn panda_denim() -> Skin {
    panda_coat("Denim Panda", rgb(0xF4, 0xF6, 0xFA), rgb(0xE2, 0xE7, 0xF0), rgb(0x4E, 0x6E, 0xA6), rgb(0x2A, 0x3A, 0x5A))
}

pub fn panda_lavender() -> Skin {
    panda_coat("Lavender Panda", rgb(0xFA, 0xF7, 0xFF), rgb(0xEC, 0xE6, 0xF6), rgb(0x9A, 0x86, 0xC8), rgb(0x52, 0x46, 0x72))
}

// ---- bunny ----

pub fn bunny_snow() -> Skin {
    variant(bunny, "Snow Bunny", |p| {
        let white = rgb(0xFF, 0xFD, 0xFA);
        fur(p, white, rgb(0xF2, 0xEE, 0xEA));
        p.ear_outer = rgb(0xF6, 0xF1, 0xEC);
        p.outline = rgb(0x7A, 0x66, 0x66);
        p.markings = rgb(0xE6, 0xDE, 0xDA);
        p.iris = Some(rgb(0xD8, 0x5A, 0x78));
    })
}

pub fn bunny_grey() -> Skin {
    variant(bunny, "Grey Bunny", |p| {
        fur(p, rgb(0xB2, 0xAE, 0xB0), rgb(0xA2, 0x9E, 0xA0));
        p.ear_outer = rgb(0xA8, 0xA4, 0xA6);
        p.outline = rgb(0x4E, 0x4A, 0x4E);
        p.mouth = rgb(0x4A, 0x40, 0x42);
        p.markings = rgb(0x92, 0x8E, 0x90);
    })
}

pub fn bunny_chocolate() -> Skin {
    variant(bunny, "Chocolate Bunny", |p| {
        fur(p, rgb(0x8A, 0x66, 0x52), rgb(0x7A, 0x58, 0x46));
        p.ear_outer = rgb(0x80, 0x5E, 0x4A);
        p.belly = rgb(0xF4, 0xE6, 0xD8);
        p.paws = rgb(0xF4, 0xE6, 0xD8);
        p.tail = rgb(0xF4, 0xE6, 0xD8);
        p.tail_tip = rgb(0xF4, 0xE6, 0xD8);
        p.outline = rgb(0x3E, 0x28, 0x1E);
        p.mouth = rgb(0x3E, 0x28, 0x1E);
        p.markings = rgb(0x6E, 0x4E, 0x3E);
    })
}

pub fn bunny_dutch() -> Skin {
    let black = rgb(0x45, 0x3E, 0x42);
    let mut s = variant(bunny, "Dutch Bunny", |p| {
        let white = rgb(0xFF, 0xFD, 0xF8);
        p.body = white;
        p.body_shade = Some(rgb(0xF0, 0xEA, 0xE2));
        p.legs = white;
        p.ear_outer = black;
        p.ear_inner = rgb(0xC9, 0x96, 0xA0);
        p.outline = rgb(0x3A, 0x32, 0x36);
        p.markings = black;
    });
    // Dark cheeks and crown with a white blaze between the eyes, and a dark back.
    s.marks = vec![
        patch(Space::Head, black, blob(pt(-30.0, -10.0), 24.0, 30.0, 0.15, 0.06, 1.0)),
        patch(Space::Head, black, blob(pt(30.0, -10.0), 24.0, 30.0, -0.15, 0.06, 2.0)),
        patch(Space::Body, black, blob(pt(0.0, -150.0), 80.0, 56.0, 0.0, 0.0, 0.0)),
    ];
    s
}

// ---- frog ----

/// Frogs: one skin colour all over with a pale belly.
fn frog_coat(name: &str, body: Rgba, shade: Rgba, belly: Rgba, outline: Rgba) -> Skin {
    variant(frog, name, |p| {
        p.body = body;
        p.body_shade = Some(shade);
        p.belly = belly;
        p.legs = body;
        p.paws = body;
        p.pads = body.mix(belly, 0.45);
        p.ear_outer = body;
        p.ear_inner = body;
        p.tail = body;
        p.tail_tip = body;
        p.nose = outline;
        p.mouth = outline;
        p.outline = outline;
        p.markings = shade.mix(outline, 0.2);
    })
}

pub fn frog_blue() -> Skin {
    let mut s = frog_coat("Blue Dart Frog", rgb(0x52, 0x8E, 0xE0), rgb(0x44, 0x7C, 0xCE), rgb(0xBE, 0xD8, 0xF6), rgb(0x1E, 0x2E, 0x5A));
    let spot = rgb(0x22, 0x2A, 0x44);
    s.marks = vec![
        patch(Space::Head, spot, blob(pt(-38.0, -12.0), 5.0, 4.0, 0.3, 0.1, 1.0)),
        patch(Space::Head, spot, blob(pt(40.0, 6.0), 4.0, 3.4, -0.2, 0.1, 2.0)),
        patch(Space::Head, spot, blob(pt(10.0, -36.0), 3.6, 3.0, 0.0, 0.1, 3.0)),
        patch(Space::Body, spot, blob(pt(-36.0, -110.0), 8.0, 6.0, 0.3, 0.1, 4.0)),
        patch(Space::Body, spot, blob(pt(30.0, -70.0), 7.0, 5.5, -0.4, 0.1, 5.0)),
        patch(Space::Body, spot, blob(pt(10.0, -150.0), 6.0, 5.0, 0.0, 0.1, 6.0)),
    ];
    s
}

pub fn frog_golden() -> Skin {
    frog_coat("Golden Frog", rgb(0xF4, 0xC8, 0x4C), rgb(0xE8, 0xB4, 0x38), rgb(0xFF, 0xF2, 0xC4), rgb(0x6A, 0x4A, 0x14))
}

pub fn frog_tomato() -> Skin {
    frog_coat("Tomato Frog", rgb(0xEC, 0x6A, 0x44), rgb(0xDC, 0x58, 0x34), rgb(0xFF, 0xD8, 0xB8), rgb(0x6A, 0x22, 0x14))
}

pub fn frog_lilac() -> Skin {
    frog_coat("Lilac Frog", rgb(0xB8, 0x9C, 0xE0), rgb(0xA6, 0x88, 0xD2), rgb(0xF0, 0xE8, 0xFA), rgb(0x4A, 0x36, 0x6E))
}

// ---- fox ----

pub fn fox_arctic() -> Skin {
    variant(fox, "Arctic Fox", |p| {
        fur(p, rgb(0xF6, 0xF5, 0xF2), rgb(0xE6, 0xE6, 0xE4));
        p.belly = rgb(0xFF, 0xFF, 0xFF);
        p.paws = rgb(0xE2, 0xE2, 0xE0);
        p.pads = rgb(0x8E, 0x86, 0x88);
        p.ear_outer = rgb(0xEC, 0xEC, 0xEA);
        p.ear_inner = rgb(0xF6, 0xD6, 0xDA);
        p.tail_tip = rgb(0xFF, 0xFF, 0xFF);
        p.outline = rgb(0x5A, 0x58, 0x62);
        p.markings = rgb(0xCE, 0xCE, 0xD2);
        p.iris = Some(rgb(0x5A, 0x9C, 0xD8));
    })
}

pub fn fox_silver() -> Skin {
    variant(fox, "Silver Fox", |p| {
        fur(p, rgb(0x5C, 0x5F, 0x68), rgb(0x4E, 0x51, 0x5A));
        p.belly = rgb(0xD8, 0xDA, 0xDE);
        p.paws = rgb(0x2E, 0x2E, 0x34);
        p.ear_outer = rgb(0x54, 0x57, 0x60);
        p.ear_inner = rgb(0xC8, 0xCA, 0xD0);
        p.tail_tip = rgb(0xF6, 0xF6, 0xF8);
        p.outline = rgb(0x26, 0x27, 0x2E);
        p.markings = rgb(0x2E, 0x2E, 0x34);
    })
}

pub fn fox_fennec() -> Skin {
    let mut s = variant(fox, "Fennec Fox", |p| {
        fur(p, rgb(0xEE, 0xD0, 0xA2), rgb(0xE2, 0xC0, 0x8E));
        p.belly = rgb(0xFF, 0xF6, 0xE8);
        p.paws = rgb(0xE2, 0xC0, 0x8E);
        p.pads = rgb(0xB8, 0x8E, 0x70);
        p.ear_outer = rgb(0xE6, 0xC6, 0x96);
        p.ear_inner = rgb(0xFA, 0xD6, 0xC6);
        p.tail_tip = rgb(0x4A, 0x3A, 0x30);
        p.outline = rgb(0x6E, 0x4E, 0x30);
        p.markings = rgb(0xC9, 0xA2, 0x70);
    });
    // Fennecs are all ears.
    s.shape.ear_size = 1.3;
    s
}

pub fn fox_golden() -> Skin {
    variant(fox, "Golden Fox", |p| {
        fur(p, rgb(0xF4, 0xB6, 0x52), rgb(0xE8, 0xA2, 0x40));
        p.ear_outer = rgb(0xEE, 0xAC, 0x4A);
        p.outline = rgb(0x6A, 0x42, 0x18);
        p.markings = rgb(0x5A, 0x40, 0x30);
        p.paws = rgb(0x5A, 0x40, 0x30);
    })
}

// ---- koala ----

/// Koalas: one fur colour, a pale chest and pale ear fluff.
fn koala_coat(name: &str, body: Rgba, shade: Rgba, fluff: Rgba, nose: Rgba, outline: Rgba) -> Skin {
    variant(koala, name, |p| {
        fur(p, body, shade);
        p.ear_outer = body.mix(shade, 0.4);
        p.paws = shade.mix(outline, 0.15);
        p.pads = shade.mix(outline, 0.4);
        p.belly = fluff;
        p.ear_inner = fluff;
        p.tail_tip = body;
        p.nose = nose;
        p.mouth = nose;
        p.outline = outline;
        p.markings = shade.mix(outline, 0.25);
    })
}

pub fn koala_brown() -> Skin {
    koala_coat("Brown Koala", rgb(0xA8, 0x8C, 0x78), rgb(0x98, 0x7C, 0x68), rgb(0xF4, 0xEC, 0xE2), rgb(0x3A, 0x2C, 0x26), rgb(0x46, 0x34, 0x2A))
}

pub fn koala_snow() -> Skin {
    koala_coat("Snow Koala", rgb(0xEE, 0xEC, 0xEA), rgb(0xDE, 0xDC, 0xDA), rgb(0xFF, 0xFF, 0xFF), rgb(0x5A, 0x52, 0x58), rgb(0x6A, 0x66, 0x6E))
}

pub fn koala_charcoal() -> Skin {
    koala_coat("Charcoal Koala", rgb(0x6E, 0x70, 0x7A), rgb(0x60, 0x62, 0x6C), rgb(0xE6, 0xE4, 0xE2), rgb(0x24, 0x22, 0x28), rgb(0x2C, 0x2C, 0x34))
}

pub fn koala_lilac() -> Skin {
    koala_coat("Lilac Koala", rgb(0xB8, 0xAC, 0xCC), rgb(0xA8, 0x9C, 0xBE), rgb(0xF6, 0xF2, 0xFA), rgb(0x46, 0x3C, 0x56), rgb(0x4E, 0x44, 0x60))
}

#[cfg(test)]
mod tests {
    use crate::skin::{parse_skin, species_default};
    use crate::species::ALL;

    #[test]
    fn every_species_has_a_coat_that_round_trips() {
        for s in ALL {
            let skin = species_default(s);
            assert_eq!(skin.species, s, "{}", s.id());
            let back = parse_skin(&skin.to_toml()).unwrap_or_else(|e| panic!("{}: {e}", s.id()));
            assert_eq!(back, skin, "{}", s.id());
        }
    }
}
