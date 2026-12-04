//! DeskFur's own popup menu for Linux (X11 has no native menus and DeskFur doesn't pull in
//! a GUI toolkit). This module is the menu's logic and drawing in screen coordinates; the
//! app gives each open level a window and forwards pointer and key events.

use deskfur_core::app::MenuItem;
use deskfur_core::tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

use crate::text::Text;

const PAPER: [u8; 3] = [0xFF, 0xFD, 0xF8];
const INK: [u8; 3] = [0x3A, 0x24, 0x18];
const MUTED: [u8; 3] = [0x8F, 0x82, 0x79];
const HOVER: [u8; 3] = [0xF5, 0xD7, 0xBC];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Bounds {
    fn contains(&self, p: (i32, i32)) -> bool {
        p.0 >= self.x && p.1 >= self.y && p.0 < self.x + self.w && p.1 < self.y + self.h
    }
}

struct Row {
    y: i32,
    h: i32,
}

pub struct Level {
    pub items: Vec<MenuItem>,
    pub bounds: Bounds,
    rows: Vec<Row>,
    pub hover: Option<usize>,
    /// The row of the previous level that opened this one.
    parent_row: Option<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    Close,
    Command(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuKey {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Escape,
}

pub struct Menu {
    pub levels: Vec<Level>,
    scale: f32,
    screen: Bounds,
    /// Bumped whenever something visible changes, so the app knows to redraw.
    pub generation: u64,
}

struct Metrics {
    font: f32,
    row: i32,
    sep: i32,
    pad: i32,
    gutter: i32,
    min_w: i32,
}

fn metrics(s: f32) -> Metrics {
    Metrics {
        font: 14.0 * s,
        row: (27.0 * s).round() as i32,
        sep: (9.0 * s).round() as i32,
        pad: (6.0 * s).round() as i32,
        gutter: (28.0 * s).round() as i32,
        min_w: (190.0 * s).round() as i32,
    }
}

fn selectable(it: &MenuItem) -> bool {
    matches!(it, MenuItem::Item { enabled: true, .. } | MenuItem::Sub { .. })
}

fn label(it: &MenuItem) -> &str {
    match it {
        MenuItem::Item { label, .. } | MenuItem::Sub { label, .. } => label,
        MenuItem::Separator => "",
    }
}

impl Menu {
    /// Opens `items` with its top-left corner near `at`, kept inside `screen`.
    pub fn open(items: Vec<MenuItem>, at: (i32, i32), screen: Bounds, scale: f32, text: &Text) -> Menu {
        let mut m = Menu { levels: Vec::new(), scale, screen, generation: 0 };
        let level = m.layout(items, text, None);
        let (w, h) = (level.bounds.w, level.bounds.h);
        let x = if at.0 + w > screen.x + screen.w { at.0 - w } else { at.0 };
        let y = if at.1 + h > screen.y + screen.h { at.1 - h } else { at.1 };
        m.push(level, x, y);
        m
    }

    fn layout(&self, items: Vec<MenuItem>, text: &Text, parent_row: Option<usize>) -> Level {
        let k = metrics(self.scale);
        let mut rows = Vec::with_capacity(items.len());
        let mut y = k.pad;
        let mut widest = 0.0f32;
        for it in &items {
            let h = if matches!(it, MenuItem::Separator) { k.sep } else { k.row };
            rows.push(Row { y, h });
            y += h;
            widest = widest.max(text.width(label(it), k.font));
        }
        let w = (widest.ceil() as i32 + 2 * k.gutter).max(k.min_w).min(self.screen.w.max(k.min_w));
        Level { items, bounds: Bounds { x: 0, y: 0, w, h: y + k.pad }, rows, hover: None, parent_row }
    }

    fn push(&mut self, mut level: Level, x: i32, y: i32) {
        let s = self.screen;
        level.bounds.x = x.clamp(s.x, (s.x + s.w - level.bounds.w).max(s.x));
        level.bounds.y = y.clamp(s.y, (s.y + s.h - level.bounds.h).max(s.y));
        self.levels.push(level);
        self.generation += 1;
    }

    fn truncate(&mut self, n: usize) {
        if self.levels.len() > n {
            self.levels.truncate(n);
            self.generation += 1;
        }
    }

    fn set_hover(&mut self, level: usize, row: Option<usize>) {
        if self.levels[level].hover != row {
            self.levels[level].hover = row;
            self.generation += 1;
        }
    }

    /// Opens the submenu of row `r` of level `l` (closing anything deeper).
    fn open_sub(&mut self, l: usize, r: usize, text: &Text) {
        if self.levels.get(l + 1).is_some_and(|next| next.parent_row == Some(r)) {
            return;
        }
        self.truncate(l + 1);
        let MenuItem::Sub { items, .. } = &self.levels[l].items[r] else { return };
        let sub = self.layout(items.clone(), text, Some(r));
        let k = metrics(self.scale);
        let parent = self.levels[l].bounds;
        let overlap = (4.0 * self.scale) as i32;
        let x = if parent.x + parent.w + sub.bounds.w - overlap > self.screen.x + self.screen.w {
            parent.x - sub.bounds.w + overlap
        } else {
            parent.x + parent.w - overlap
        };
        let y = parent.y + self.levels[l].rows[r].y - k.pad;
        self.push(sub, x, y);
    }

    fn hit(&self, p: (i32, i32)) -> Option<(usize, Option<usize>)> {
        let l = (0..self.levels.len()).rev().find(|&l| self.levels[l].bounds.contains(p))?;
        let lv = &self.levels[l];
        let y = p.1 - lv.bounds.y;
        let row = lv.rows.iter().position(|r| y >= r.y && y < r.y + r.h).filter(|&r| selectable(&lv.items[r]));
        Some((l, row))
    }

    pub fn motion(&mut self, p: (i32, i32), text: &Text) {
        match self.hit(p) {
            Some((l, Some(r))) => {
                self.set_hover(l, Some(r));
                if matches!(self.levels[l].items[r], MenuItem::Sub { .. }) {
                    self.open_sub(l, r, text);
                } else {
                    self.truncate(l + 1);
                }
            }
            Some((l, None)) => {
                self.set_hover(l, None);
                self.truncate(l + 1);
            }
            None => {
                // Off the menu: forget the hover of the deepest level only, so the path of
                // open submenus stays highlighted.
                let last = self.levels.len() - 1;
                if self.levels[last].hover.is_some_and(|r| !matches!(self.levels[last].items[r], MenuItem::Sub { .. })) {
                    self.set_hover(last, None);
                }
            }
        }
    }

    pub fn press(&mut self, p: (i32, i32)) -> Outcome {
        if self.hit(p).is_none() {
            Outcome::Close
        } else {
            Outcome::Nothing
        }
    }

    pub fn release(&mut self, p: (i32, i32), text: &Text) -> Outcome {
        match self.hit(p) {
            Some((l, Some(r))) => self.activate(l, r, text),
            _ => Outcome::Nothing,
        }
    }

    fn activate(&mut self, l: usize, r: usize, text: &Text) -> Outcome {
        match &self.levels[l].items[r] {
            MenuItem::Item { id, enabled: true, .. } => Outcome::Command(*id),
            MenuItem::Sub { .. } => {
                self.open_sub(l, r, text);
                Outcome::Nothing
            }
            _ => Outcome::Nothing,
        }
    }

    pub fn key(&mut self, key: MenuKey, text: &Text) -> Outcome {
        let l = self.levels.len() - 1;
        let n = self.levels[l].items.len();
        let step = |from: Option<usize>, down: bool, items: &[MenuItem]| -> Option<usize> {
            let mut i = from.unwrap_or(if down { n - 1 } else { 0 });
            for _ in 0..n {
                i = if down { (i + 1) % n } else { (i + n - 1) % n };
                if selectable(&items[i]) {
                    return Some(i);
                }
            }
            None
        };
        match key {
            MenuKey::Escape => {
                if l == 0 {
                    return Outcome::Close;
                }
                self.truncate(l);
            }
            MenuKey::Up | MenuKey::Down => {
                let next = step(self.levels[l].hover, key == MenuKey::Down, &self.levels[l].items);
                self.set_hover(l, next);
            }
            MenuKey::Left => {
                if l > 0 {
                    self.truncate(l);
                }
            }
            MenuKey::Right | MenuKey::Enter => {
                if let Some(r) = self.levels[l].hover {
                    let out = self.activate(l, r, text);
                    if self.levels.len() > l + 1 {
                        let first = step(None, true, &self.levels[l + 1].items);
                        self.set_hover(l + 1, first);
                    }
                    if key == MenuKey::Enter {
                        return out;
                    }
                }
            }
        }
        Outcome::Nothing
    }

    /// Draws level `l` (premultiplied RGBA, the size of its bounds).
    pub fn render(&self, l: usize, text: &Text) -> Option<Pixmap> {
        let lv = self.levels.get(l)?;
        let s = self.scale;
        let k = metrics(s);
        let (w, h) = (lv.bounds.w.max(1) as u32, lv.bounds.h.max(1) as u32);
        let mut pm = Pixmap::new(w, h)?;
        let border = (2.0 * s).max(1.0);
        let radius = 10.0 * s;
        let panel = rounded(border / 2.0, border / 2.0, w as f32 - border, h as f32 - border, radius);
        let mut paint = Paint { anti_alias: true, ..Default::default() };
        if let Some(p) = &panel {
            paint.set_color_rgba8(PAPER[0], PAPER[1], PAPER[2], 255);
            pm.fill_path(p, &paint, FillRule::Winding, Transform::identity(), None);
        }
        for (i, (it, row)) in lv.items.iter().zip(&lv.rows).enumerate() {
            let y = row.y as f32;
            match it {
                MenuItem::Separator => {
                    let line_y = y + row.h as f32 / 2.0;
                    if let Some(r) = Rect::from_xywh(k.gutter as f32 * 0.5, line_y - 0.5 * s, w as f32 - k.gutter as f32, s.max(1.0)) {
                        paint.set_color_rgba8(INK[0], INK[1], INK[2], 40);
                        pm.fill_rect(r, &paint, Transform::identity(), None);
                    }
                }
                MenuItem::Item { label, checked, enabled, .. } => {
                    if lv.hover == Some(i) {
                        hover_bg(&mut pm, &mut paint, y, row.h as f32, w as f32, s);
                    }
                    let color = if *enabled { INK } else { MUTED };
                    if *checked {
                        check(&mut pm, k.gutter as f32 * 0.5, y + row.h as f32 * 0.5, s, color);
                    }
                    text.draw(&mut pm, label, k.gutter as f32, y + row.h as f32 * 0.5 + k.font * 0.36, k.font, color);
                }
                MenuItem::Sub { label, .. } => {
                    let open = self.levels.get(l + 1).is_some_and(|n| n.parent_row == Some(i));
                    if lv.hover == Some(i) || open {
                        hover_bg(&mut pm, &mut paint, y, row.h as f32, w as f32, s);
                    }
                    text.draw(&mut pm, label, k.gutter as f32, y + row.h as f32 * 0.5 + k.font * 0.36, k.font, INK);
                    chevron(&mut pm, w as f32 - k.gutter as f32 * 0.55, y + row.h as f32 * 0.5, s);
                }
            }
        }
        if let Some(p) = &panel {
            paint.set_color_rgba8(INK[0], INK[1], INK[2], 255);
            let stroke = Stroke { width: border, ..Default::default() };
            pm.stroke_path(p, &paint, &stroke, Transform::identity(), None);
        }
        Some(pm)
    }
}

fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<deskfur_core::tiny_skia::Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

fn hover_bg(pm: &mut Pixmap, paint: &mut Paint, y: f32, h: f32, w: f32, s: f32) {
    let inset = 5.0 * s;
    if let Some(p) = rounded(inset, y + 1.0 * s, w - 2.0 * inset, h - 2.0 * s, 6.0 * s) {
        paint.set_color(Color::from_rgba8(HOVER[0], HOVER[1], HOVER[2], 255));
        pm.fill_path(&p, paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn line_paint(rgb: [u8; 3]) -> Paint<'static> {
    let mut p = Paint { anti_alias: true, ..Default::default() };
    p.set_color_rgba8(rgb[0], rgb[1], rgb[2], 255);
    p
}

fn check(pm: &mut Pixmap, cx: f32, cy: f32, s: f32, rgb: [u8; 3]) {
    let mut pb = PathBuilder::new();
    pb.move_to(cx - 5.0 * s, cy);
    pb.line_to(cx - 1.5 * s, cy + 3.5 * s);
    pb.line_to(cx + 5.0 * s, cy - 4.0 * s);
    if let Some(p) = pb.finish() {
        let stroke = Stroke { width: 2.0 * s, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        pm.stroke_path(&p, &line_paint(rgb), &stroke, Transform::identity(), None);
    }
}

fn chevron(pm: &mut Pixmap, cx: f32, cy: f32, s: f32) {
    let mut pb = PathBuilder::new();
    pb.move_to(cx - 2.0 * s, cy - 4.5 * s);
    pb.line_to(cx + 2.5 * s, cy);
    pb.line_to(cx - 2.0 * s, cy + 4.5 * s);
    if let Some(p) = pb.finish() {
        let stroke = Stroke { width: 1.8 * s, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        pm.stroke_path(&p, &line_paint(INK), &stroke, Transform::identity(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<MenuItem> {
        vec![
            MenuItem::Item { id: 1, label: "One".into(), checked: true, enabled: true },
            MenuItem::Separator,
            MenuItem::Sub { label: "More".into(), items: vec![MenuItem::Item { id: 2, label: "Two".into(), checked: false, enabled: true }] },
            MenuItem::Item { id: 3, label: "Off".into(), checked: false, enabled: false },
        ]
    }

    const SCREEN: Bounds = Bounds { x: 0, y: 0, w: 1920, h: 1080 };

    #[test]
    fn hover_opens_submenus_and_clicks_return_commands() {
        let text = Text::new();
        let mut m = Menu::open(items(), (100, 100), SCREEN, 1.0, &text);
        let top = m.levels[0].bounds;
        let row_y = |r: usize, m: &Menu| m.levels[0].bounds.y + m.levels[0].rows[r].y + 3;
        m.motion((top.x + 30, row_y(2, &m)), &text);
        assert_eq!(m.levels.len(), 2, "submenu opened");
        let sub = m.levels[1].bounds;
        assert!(sub.x >= top.x + top.w - 10);
        let p = (sub.x + 30, sub.y + m.levels[1].rows[0].y + 3);
        m.motion(p, &text);
        assert_eq!(m.release(p, &text), Outcome::Command(2));
        // Disabled items do nothing; clicking outside closes.
        let off = (top.x + 30, row_y(3, &m));
        m.motion(off, &text);
        assert_eq!(m.levels.len(), 1, "moving to another row closes the submenu");
        assert_eq!(m.release(off, &text), Outcome::Nothing);
        assert_eq!(m.press((5, 5)), Outcome::Close);
    }

    #[test]
    fn keyboard_navigation() {
        let text = Text::new();
        let mut m = Menu::open(items(), (100, 100), SCREEN, 1.0, &text);
        m.key(MenuKey::Down, &text);
        assert_eq!(m.levels[0].hover, Some(0));
        m.key(MenuKey::Down, &text);
        assert_eq!(m.levels[0].hover, Some(2), "separator and disabled rows are skipped");
        m.key(MenuKey::Right, &text);
        assert_eq!(m.levels.len(), 2);
        assert_eq!(m.key(MenuKey::Enter, &text), Outcome::Command(2));
        m.key(MenuKey::Escape, &text);
        assert_eq!(m.levels.len(), 1);
        assert_eq!(m.key(MenuKey::Escape, &text), Outcome::Close);
    }

    #[test]
    fn menus_stay_on_screen_and_render() {
        let text = Text::new();
        let m = Menu::open(items(), (1910, 1075), SCREEN, 1.5, &text);
        let b = m.levels[0].bounds;
        assert!(b.x + b.w <= 1920 && b.y + b.h <= 1080 && b.x >= 0 && b.y >= 0);
        let pm = m.render(0, &text).unwrap();
        assert_eq!((pm.width() as i32, pm.height() as i32), (b.w, b.h));
        // The panel is opaque in the middle and see-through in the corner.
        let px = |x: u32, y: u32| pm.data()[((y * pm.width() + x) * 4 + 3) as usize];
        assert_eq!(px(b.w as u32 / 2, b.h as u32 / 2), 255);
        assert_eq!(px(0, 0), 0);
    }
}
