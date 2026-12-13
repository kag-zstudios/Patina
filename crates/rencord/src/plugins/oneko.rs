//! Port of Vencord's oneko: a cat that chases the pointer. Vencord runs
//! adryd325's oneko.js; this is the same walk, idle and sleep logic, stepped
//! ten times a second, with the cat drawn from oneko.js' own sprite sheet.

use crate::{Plugin, PluginMeta};

pub const ID: &str = "oneko";

/// oneko.js' sprite sheet at the commit Vencord pins (8 by 4 cells of 32 px).
pub const SPRITE_URL: &str = "https://raw.githubusercontent.com/adryd325/oneko.js/14bab15a755d0e35cd4ae19c931d96d306f99f42/oneko.gif";
/// One cell of the sheet, in pixels.
pub const CELL: f32 = 32.0;
/// How often the cat moves (oneko.js' 100 ms frames).
pub const STEP_MS: u64 = 100;
const SPEED: f32 = 10.0;

pub struct Oneko;

impl Plugin for Oneko {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "oneko",
            description: "cat follow mouse (real)",
            authors: &["RustCord"],
            vencord_equivalent: Some("oneko"),
            default_enabled: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Idle {
    Sleeping,
    ScratchSelf,
    ScratchWallN,
    ScratchWallS,
    ScratchWallE,
    ScratchWallW,
}

/// oneko.js' sprite sets as (column, row) cells of the sheet.
fn sprites(name: &str) -> &'static [(u8, u8)] {
    match name {
        "alert" => &[(7, 3)],
        "scratchSelf" => &[(5, 0), (6, 0), (7, 0)],
        "scratchWallN" => &[(0, 0), (0, 1)],
        "scratchWallS" => &[(7, 1), (6, 2)],
        "scratchWallE" => &[(2, 2), (2, 3)],
        "scratchWallW" => &[(4, 0), (4, 1)],
        "tired" => &[(3, 2)],
        "sleeping" => &[(2, 0), (2, 1)],
        "N" => &[(1, 2), (1, 3)],
        "NE" => &[(0, 2), (0, 3)],
        "E" => &[(3, 0), (3, 1)],
        "SE" => &[(5, 1), (5, 2)],
        "S" => &[(6, 3), (7, 2)],
        "SW" => &[(5, 3), (6, 1)],
        "W" => &[(4, 2), (4, 3)],
        "NW" => &[(1, 0), (1, 1)],
        _ => &[(3, 3)],
    }
}

fn sprite(name: &str, frame: u32) -> (u8, u8) {
    let set = sprites(name);
    set[frame as usize % set.len()]
}

/// The cat: where it is and what it's doing.
#[derive(Clone, Debug)]
pub struct Neko {
    /// Its centre, in points from the window's top left.
    pub pos: [f32; 2],
    frames: u32,
    idle_time: u32,
    idle: Option<Idle>,
    idle_frame: u32,
    /// The sheet cell to draw (column, row).
    pub cell: (u8, u8),
}

impl Default for Neko {
    fn default() -> Self {
        Self { pos: [32.0, 32.0], frames: 0, idle_time: 0, idle: None, idle_frame: 0, cell: sprite("idle", 0) }
    }
}

impl Neko {
    /// One 100 ms step towards `mouse` inside a window of `size`. `roll` is a
    /// random number (oneko.js' 1-in-200 chance of an idle animation, and
    /// which one).
    pub fn step(&mut self, mouse: [f32; 2], size: [f32; 2], roll: u32) {
        self.frames = self.frames.wrapping_add(1);
        let (dx, dy) = (self.pos[0] - mouse[0], self.pos[1] - mouse[1]);
        let distance = dx.hypot(dy);
        if distance < SPEED || distance < 48.0 {
            self.idle(size, roll);
            return;
        }
        self.idle = None;
        self.idle_frame = 0;
        if self.idle_time > 1 {
            self.cell = sprite("alert", 0);
            self.idle_time = self.idle_time.min(7) - 1;
            return;
        }
        let mut dir = String::new();
        if dy / distance > 0.5 {
            dir.push('N');
        }
        if dy / distance < -0.5 {
            dir.push('S');
        }
        if dx / distance > 0.5 {
            dir.push('W');
        }
        if dx / distance < -0.5 {
            dir.push('E');
        }
        self.cell = sprite(&dir, self.frames);
        self.pos[0] -= dx / distance * SPEED;
        self.pos[1] -= dy / distance * SPEED;
        self.pos[0] = self.pos[0].clamp(16.0, (size[0] - 16.0).max(16.0));
        self.pos[1] = self.pos[1].clamp(16.0, (size[1] - 16.0).max(16.0));
    }

    fn idle(&mut self, size: [f32; 2], roll: u32) {
        self.idle_time += 1;
        if self.idle_time > 10 && roll.is_multiple_of(200) && self.idle.is_none() {
            let mut choices = vec![Idle::Sleeping, Idle::ScratchSelf];
            if self.pos[0] < 32.0 {
                choices.push(Idle::ScratchWallW);
            }
            if self.pos[1] < 32.0 {
                choices.push(Idle::ScratchWallN);
            }
            if self.pos[0] > size[0] - 32.0 {
                choices.push(Idle::ScratchWallE);
            }
            if self.pos[1] > size[1] - 32.0 {
                choices.push(Idle::ScratchWallS);
            }
            self.idle = Some(choices[(roll / 200) as usize % choices.len()]);
        }
        let name = match self.idle {
            Some(Idle::Sleeping) => {
                if self.idle_frame < 8 {
                    self.cell = sprite("tired", 0);
                } else {
                    self.cell = sprite("sleeping", self.idle_frame / 4);
                    if self.idle_frame > 192 {
                        self.idle = None;
                        self.idle_frame = 0;
                        return;
                    }
                }
                self.idle_frame += 1;
                return;
            }
            Some(Idle::ScratchSelf) => "scratchSelf",
            Some(Idle::ScratchWallN) => "scratchWallN",
            Some(Idle::ScratchWallS) => "scratchWallS",
            Some(Idle::ScratchWallE) => "scratchWallE",
            Some(Idle::ScratchWallW) => "scratchWallW",
            None => {
                self.cell = sprite("idle", 0);
                return;
            }
        };
        self.cell = sprite(name, self.idle_frame);
        if self.idle_frame > 9 {
            self.idle = None;
            self.idle_frame = 0;
            return;
        }
        self.idle_frame += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!Oneko.meta().default_enabled);
    }

    #[test]
    fn runs_towards_the_pointer_and_settles() {
        let mut n = Neko::default();
        let size = [800.0, 600.0];
        n.step([400.0, 32.0], size, 1);
        assert_eq!(n.cell, sprite("E", 1), "runs east");
        assert!((n.pos[0] - 42.0).abs() < 0.01);
        for _ in 0..100 {
            n.step([400.0, 32.0], size, 1);
        }
        assert!((n.pos[0] - 400.0).abs() < 48.0, "caught up");
        assert_eq!(n.cell, sprite("idle", 0));
        // Idle long enough: it is alerted before running off again.
        n.step([40.0, 500.0], size, 1);
        assert_eq!(n.cell, sprite("alert", 0));
    }

    #[test]
    fn falls_asleep_when_idle() {
        let mut n = Neko::default();
        for _ in 0..11 {
            n.step([32.0, 32.0], [800.0, 600.0], 1);
        }
        n.step([32.0, 32.0], [800.0, 600.0], 0);
        assert_eq!(n.cell, sprite("tired", 0));
        for _ in 0..10 {
            n.step([32.0, 32.0], [800.0, 600.0], 1);
        }
        assert_eq!(n.cell, sprite("sleeping", 10 / 4));
    }

    #[test]
    fn stays_in_the_window() {
        let mut n = Neko::default();
        for _ in 0..50 {
            n.step([-500.0, -500.0], [800.0, 600.0], 1);
        }
        assert_eq!(n.pos, [16.0, 16.0]);
    }
}
