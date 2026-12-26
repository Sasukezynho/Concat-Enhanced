// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! Rhythmic 2D combo animation presets (`Combo`, `Comboing`), kept in their
//! own module for clean fork maintenance.

use std::f64::consts::{PI, TAU};

use crate::motion::Pose;

/// A preset move spanning a clip's whole length, modeled after CapCut-style
/// rhythmic 2D combo animations: high-velocity snap-in with elastic overshoot
/// (0%–22%), calm hold/micro-drift in the middle (22%–82%), and rapid whip-out
/// at the end (82%–100%).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Combo {
    /// Smooth pendulum tilt (`-8deg -> +4deg -> 0deg` in, subtle hold, `-6deg` out).
    Pendulum1,
    /// Mirror of [`Combo::Pendulum1`] (`+8deg -> -4deg -> 0deg` in, `+6deg` out).
    Pendulum2,
    /// Snaps in `1.55x -> 0.96x -> 1.0x`, holds steady, then punches `1.0x -> 1.35x`.
    Zoom1,
    /// Snaps out `0.65x -> 1.04x -> 1.0x`, holds steady, then shrinks `1.0x -> 0.72x`.
    Zoom2,
    /// Drops from above with an elastic vertical bounce, holds, then drops down.
    Bounce1,
    /// Fast diagonal whip-in from right with `-7deg` tilt, whips out left.
    DistortLeft,
    /// High-speed horizontal whip-in from right (`+45% X -> -4% X -> 0%`), out left.
    Train1,
    /// Fast `180deg` clockwise spin-in with scale settle, spins out `+180deg`.
    SpinningTop,
    /// Quick damped rotational and horizontal wobble on entry and exit.
    Wobble,
    /// Mirror of [`Combo::DistortLeft`]: diagonal whip from left with `+7deg` tilt.
    DistortRight,
    /// Mirror of [`Combo::Bounce1`]: enters from bottom, exits upward.
    Bounce2,
    /// Fast horizontal slide-in with elastic squash-and-stretch wave.
    SlideAndWave,
    /// Elastic squash-and-stretch wave on entry with fast horizontal slide-out.
    WaveAndSlide,
    /// Diagonal tilt and vertical stretch snap-in, hold, and tilted whip-out.
    DistortAndStretch,
    /// Horizontal stretch snap-in with tilted whip-out.
    StretchAndDistort,
    /// Rapid scale-up (`0.55x -> 1.12x -> 1.0x`) elastic bounce-in, zoom-out exit.
    EnlargeAndBounce,
    /// Rapid scale-down (`1.65x -> 0.92x -> 1.0x`) elastic bounce-in, shrink exit.
    ShrinkAndBounce,
    /// Smooth tilted swing-in (`-10deg -> +3deg -> 0deg`) with `1.12x` base scale.
    SwayIn,
    /// Subtle hold followed by smooth tilted swing-out (`0deg -> +10deg`).
    SwayOut,
    /// Counter-clockwise mirror of [`Combo::SpinningTop`].
    SpinningTop2,
    /// Pivots and drops in from left to right, falls right on exit.
    FallRight,
    /// Drops diagonally toward bottom-right with `+10deg` tilt.
    FallBottomRight,
    /// Left-to-right fast horizontal whip (`-45% X -> +4% X -> 0%`, `+45% X` out).
    Train2,
    /// Bottom-to-top fast vertical whip (`+45% Y -> -4% Y -> 0%`, `-45% Y` out).
    Train3,
    /// Top-to-bottom fast vertical whip (`-45% Y -> +4% Y -> 0%`, `+45% Y` out).
    Train4,
    /// Drops diagonally toward bottom-left with `-10deg` tilt.
    FallBottomLeft,
    /// Pivots and drops in from right to left, falls left on exit.
    FallLeft,
    /// Zooms in anchored toward the left, settles center, zooms out left.
    LeftZoom,
    /// Zooms in anchored toward the right, settles center, zooms out right.
    RightZoom,
    /// Elastic forward-and-back zoom/tilt yo-yo pulse (`1.25x -> 0.92x -> 1.05x -> 1.0x`).
    YoYo1,
    /// Mirror of [`Combo::YoYo1`] with reverse zoom pulse and `+5deg` tilt.
    YoYo2,
    /// Smooth camera pan left-to-right (`-15% X -> +15% X`) with `1.22x` crop scale.
    PanRight,
    /// Smooth camera pan right-to-left (`+15% X -> -15% X`) with `1.22x` crop scale.
    PanLeft,
    /// Rolls in from left (`-25deg`, `-25% X`), holds center, rolls out right (`+25deg`).
    RollInAndOut1,
    /// Rolls in from right (`+25deg`, `+25% X`), holds center, rolls out left (`-25deg`).
    RollInAndOut2,
    /// Simultaneous `1.45x -> 1.0x` zoom punch with `-20deg -> 0deg` roll in and out.
    ZoomRoll,
    /// Fast diagonal slip-in from top-left with overshoot, slides out bottom-right.
    SlipAndSlide1,
    /// Fast diagonal slip-in from top-right with overshoot, slides out bottom-left.
    SlipAndSlide2,
    /// Wide rhythmic pendulum arc (`-14deg -> +10deg -> -5deg -> 0deg`), `1.22x` scale.
    PirateShip1,
}

impl Combo {
    /// Every combo preset, in the order the picker lists them.
    pub const ALL: [Combo; 39] = [
        Combo::Pendulum1,
        Combo::Pendulum2,
        Combo::Zoom1,
        Combo::Zoom2,
        Combo::Bounce1,
        Combo::DistortLeft,
        Combo::Train1,
        Combo::SpinningTop,
        Combo::Wobble,
        Combo::DistortRight,
        Combo::Bounce2,
        Combo::SlideAndWave,
        Combo::WaveAndSlide,
        Combo::DistortAndStretch,
        Combo::StretchAndDistort,
        Combo::EnlargeAndBounce,
        Combo::ShrinkAndBounce,
        Combo::SwayIn,
        Combo::SwayOut,
        Combo::SpinningTop2,
        Combo::FallRight,
        Combo::FallBottomRight,
        Combo::Train2,
        Combo::Train3,
        Combo::Train4,
        Combo::FallBottomLeft,
        Combo::FallLeft,
        Combo::LeftZoom,
        Combo::RightZoom,
        Combo::YoYo1,
        Combo::YoYo2,
        Combo::PanRight,
        Combo::PanLeft,
        Combo::RollInAndOut1,
        Combo::RollInAndOut2,
        Combo::ZoomRoll,
        Combo::SlipAndSlide1,
        Combo::SlipAndSlide2,
        Combo::PirateShip1,
    ];

    /// The combo's name in documents and the API.
    pub fn name(self) -> &'static str {
        match self {
            Combo::Pendulum1 => "pendulum-1",
            Combo::Pendulum2 => "pendulum-2",
            Combo::Zoom1 => "zoom-1",
            Combo::Zoom2 => "zoom-2",
            Combo::Bounce1 => "bounce-1",
            Combo::DistortLeft => "distort-left",
            Combo::Train1 => "train-1",
            Combo::SpinningTop => "spinning-top",
            Combo::Wobble => "wobble",
            Combo::DistortRight => "distort-right",
            Combo::Bounce2 => "bounce-2",
            Combo::SlideAndWave => "slide-and-wave",
            Combo::WaveAndSlide => "wave-and-slide",
            Combo::DistortAndStretch => "distort-and-stretch",
            Combo::StretchAndDistort => "stretch-and-distort",
            Combo::EnlargeAndBounce => "enlarge-and-bounce",
            Combo::ShrinkAndBounce => "shrink-and-bounce",
            Combo::SwayIn => "sway-in",
            Combo::SwayOut => "sway-out",
            Combo::SpinningTop2 => "spinning-top-2",
            Combo::FallRight => "fall-right",
            Combo::FallBottomRight => "fall-bottom-right",
            Combo::Train2 => "train-2",
            Combo::Train3 => "train-3",
            Combo::Train4 => "train-4",
            Combo::FallBottomLeft => "fall-bottom-left",
            Combo::FallLeft => "fall-left",
            Combo::LeftZoom => "left-zoom",
            Combo::RightZoom => "right-zoom",
            Combo::YoYo1 => "yo-yo-1",
            Combo::YoYo2 => "yo-yo-2",
            Combo::PanRight => "pan-right",
            Combo::PanLeft => "pan-left",
            Combo::RollInAndOut1 => "roll-in-and-out-1",
            Combo::RollInAndOut2 => "roll-in-and-out-2",
            Combo::ZoomRoll => "zoom-roll",
            Combo::SlipAndSlide1 => "slip-and-slide-1",
            Combo::SlipAndSlide2 => "slip-and-slide-2",
            Combo::PirateShip1 => "pirate-ship-1",
        }
    }

    /// The combo a name spells, ignoring case; also maps legacy combo names
    /// to their closest CapCut-style replacement.
    pub fn parse(name: &str) -> Option<Combo> {
        let trimmed = name.trim();
        if let Some(found) = Combo::ALL
            .into_iter()
            .find(|candidate| candidate.name().eq_ignore_ascii_case(trimmed))
        {
            return Some(found);
        }
        match trimmed.to_ascii_lowercase().as_str() {
            "pendulum-swing" => Some(Combo::Pendulum1),
            "zoom-impact" => Some(Combo::Zoom1),
            "zoom-out-punch" => Some(Combo::Zoom2),
            "slide-left-bounce" | "slide-right-bounce" => Some(Combo::Train1),
            "beat-shake" => Some(Combo::Bounce1),
            "whip-spin" => Some(Combo::SpinningTop),
            _ => None,
        }
    }

    /// The pose at normalized clip progress `u` in `0.0..=1.0`, at `amount`
    /// (`1.0` as designed, `0.0` still, `2.0` twice as strong).
    pub fn pose(self, u: f64, amount: f64) -> Pose {
        let u = u.clamp(0.0, 1.0);
        let a = amount.max(0.0);
        let mut pose = Pose::REST;
        match self {
            Combo::Pendulum1 => {
                pose.scale = 1.0 + 0.12 * a;
                pose.rotation = pendulum(u, -8.0, 4.0, 1.5, -6.0) * a;
            }
            Combo::Pendulum2 => {
                pose.scale = 1.0 + 0.12 * a;
                pose.rotation = pendulum(u, 8.0, -4.0, -1.5, 6.0) * a;
            }
            Combo::Zoom1 => {
                let d = snap_hold_whip(u, 0.20, 0.82, 0.55, -0.04, 0.35);
                pose.scale = (1.0 + d * a).max(0.05);
            }
            Combo::Zoom2 => {
                let d = snap_hold_whip(u, 0.20, 0.82, -0.35, 0.04, -0.28);
                pose.scale = (1.0 + d * a).max(0.05);
            }
            Combo::Bounce1 => {
                pose.scale = 1.0 + 0.14 * a;
                pose.dy = double_bounce(u, -0.12, 0.04, -0.015, 0.12) * a;
            }
            Combo::Bounce2 => {
                pose.scale = 1.0 + 0.14 * a;
                pose.dy = double_bounce(u, 0.12, -0.04, 0.015, -0.12) * a;
            }
            Combo::DistortLeft => {
                distort(&mut pose, u, a, 1.0);
            }
            Combo::DistortRight => {
                distort(&mut pose, u, a, -1.0);
            }
            Combo::Train1 => {
                pose.dx = snap_hold_whip(u, 0.18, 0.82, 0.45, -0.04, -0.45) * a;
            }
            Combo::Train2 => {
                pose.dx = snap_hold_whip(u, 0.18, 0.82, -0.45, 0.04, 0.45) * a;
            }
            Combo::Train3 => {
                pose.dy = snap_hold_whip(u, 0.18, 0.82, 0.45, -0.04, -0.45) * a;
            }
            Combo::Train4 => {
                pose.dy = snap_hold_whip(u, 0.18, 0.82, -0.45, 0.04, 0.45) * a;
            }
            Combo::SpinningTop => {
                spinning_top(&mut pose, u, a, 1.0);
            }
            Combo::SpinningTop2 => {
                spinning_top(&mut pose, u, a, -1.0);
            }
            Combo::Wobble => {
                pose.scale = 1.0 + 0.10 * a;
                if u < 0.22 {
                    let p = u / 0.22;
                    let decay = (1.0 - p).powi(2);
                    pose.rotation = 6.0 * a * decay * (p * 3.0 * TAU).sin();
                    pose.dx = 0.03 * a * decay * (p * 3.0 * TAU).cos();
                } else if u > 0.82 {
                    let p = (u - 0.82) / 0.18;
                    let env = ease_in_quart(p);
                    pose.rotation = -6.0 * a * env * (p * 2.5 * TAU).sin();
                    pose.dx = -0.03 * a * env;
                }
            }
            Combo::SlideAndWave => {
                if u < 0.20 {
                    let p = u / 0.20;
                    pose.dx = snap_in(p, 0.40, -0.04) * a;
                    let w = (1.0 - p) * (p * 2.0 * TAU).sin();
                    pose.stretch_x = (1.0 + 0.18 * w * a).max(0.2);
                    pose.stretch_y = (1.0 - 0.14 * w * a).max(0.2);
                } else if u > 0.82 {
                    let p = (u - 0.82) / 0.18;
                    let e = ease_in_quart(p);
                    pose.dx = -0.35 * a * e;
                    pose.stretch_x = (1.0 + 0.14 * e * a).max(0.2);
                }
            }
            Combo::WaveAndSlide => {
                if u < 0.22 {
                    let p = u / 0.22;
                    let w = (1.0 - p) * (p * 2.5 * TAU).sin();
                    pose.stretch_x = (1.0 + 0.20 * w * a).max(0.2);
                    pose.stretch_y = (1.0 - 0.16 * w * a).max(0.2);
                } else if u > 0.82 {
                    let p = (u - 0.82) / 0.18;
                    let e = ease_in_quart(p);
                    pose.dx = -0.45 * a * e;
                    pose.stretch_x = (1.0 + 0.18 * e * a).max(0.2);
                }
            }
            Combo::DistortAndStretch => {
                if u < 0.20 {
                    let p = u / 0.20;
                    pose.dx = snap_in(p, 0.22, -0.03) * a;
                    pose.rotation = -7.0 * a * (1.0 - ease_out(p));
                    pose.stretch_y = (1.0 + 0.24 * (1.0 - ease_out(p)) * a).max(0.2);
                    pose.scale = 1.0 + 0.10 * a;
                } else if u <= 0.82 {
                    pose.scale = 1.0 + 0.08 * a;
                } else {
                    let p = (u - 0.82) / 0.18;
                    let e = ease_in_quart(p);
                    pose.dx = -0.25 * a * e;
                    pose.rotation = 7.0 * a * e;
                    pose.scale = 1.0 + (0.08 + 0.14 * e) * a;
                }
            }
            Combo::StretchAndDistort => {
                if u < 0.20 {
                    let p = u / 0.20;
                    pose.stretch_x = (1.0 + 0.26 * (1.0 - ease_out(p)) * a).max(0.2);
                    pose.stretch_y = (1.0 - 0.12 * (1.0 - ease_out(p)) * a).max(0.2);
                    pose.scale = 1.0 + 0.08 * a;
                } else if u <= 0.82 {
                    pose.scale = 1.0 + 0.08 * a;
                } else {
                    let p = (u - 0.82) / 0.18;
                    let e = ease_in_quart(p);
                    pose.dx = -0.25 * a * e;
                    pose.dy = 0.06 * a * e;
                    pose.rotation = 7.0 * a * e;
                    pose.stretch_x = (1.0 + 0.18 * e * a).max(0.2);
                    pose.scale = 1.0 + (0.08 + 0.16 * e) * a;
                }
            }
            Combo::EnlargeAndBounce => {
                let d = snap_hold_whip(u, 0.22, 0.82, -0.45, 0.12, -0.35);
                pose.scale = (1.0 + d * a).max(0.05);
            }
            Combo::ShrinkAndBounce => {
                let d = snap_hold_whip(u, 0.22, 0.82, 0.65, -0.08, -0.35);
                pose.scale = (1.0 + d * a).max(0.05);
            }
            Combo::SwayIn => {
                pose.scale = 1.0 + 0.12 * a;
                if u < 0.25 {
                    pose.rotation = snap_in(u / 0.25, -10.0, 3.0) * a;
                } else if u <= 0.82 {
                    let p = (u - 0.25) / 0.57;
                    pose.rotation = 1.0 * a * (p * TAU).sin();
                } else {
                    let p = (u - 0.82) / 0.18;
                    pose.rotation = -4.0 * a * ease_in_quart(p);
                }
            }
            Combo::SwayOut => {
                pose.scale = 1.0 + 0.12 * a;
                if u < 0.20 {
                    pose.rotation = -3.0 * a * (1.0 - ease_out(u / 0.20));
                } else if u <= 0.78 {
                    let p = (u - 0.20) / 0.58;
                    pose.rotation = -1.0 * a * (p * TAU).sin();
                } else {
                    let p = (u - 0.78) / 0.22;
                    pose.rotation = 10.0 * a * ease_in_quart(p);
                }
            }
            Combo::FallRight => {
                fall(&mut pose, u, a, 1.0, 0.0);
            }
            Combo::FallLeft => {
                fall(&mut pose, u, a, -1.0, 0.0);
            }
            Combo::FallBottomRight => {
                fall(&mut pose, u, a, 1.0, 1.0);
            }
            Combo::FallBottomLeft => {
                fall(&mut pose, u, a, -1.0, 1.0);
            }
            Combo::LeftZoom => {
                side_zoom(&mut pose, u, a, 1.0);
            }
            Combo::RightZoom => {
                side_zoom(&mut pose, u, a, -1.0);
            }
            Combo::YoYo1 => {
                yoyo(&mut pose, u, a, 1.0);
            }
            Combo::YoYo2 => {
                yoyo(&mut pose, u, a, -1.0);
            }
            Combo::PanRight => {
                pose.scale = 1.0 + 0.22 * a;
                pose.dx = (-0.15 + 0.30 * ease_in_out_sine(u)) * a;
            }
            Combo::PanLeft => {
                pose.scale = 1.0 + 0.22 * a;
                pose.dx = (0.15 - 0.30 * ease_in_out_sine(u)) * a;
            }
            Combo::RollInAndOut1 => {
                roll_in_out(&mut pose, u, a, 1.0);
            }
            Combo::RollInAndOut2 => {
                roll_in_out(&mut pose, u, a, -1.0);
            }
            Combo::ZoomRoll => {
                if u < 0.20 {
                    let p = u / 0.20;
                    let inv = 1.0 - ease_out(p);
                    pose.scale = (1.0 + 0.45 * inv * a).max(0.05);
                    pose.rotation = -20.0 * inv * a;
                } else if u > 0.82 {
                    let p = (u - 0.82) / 0.18;
                    let e = ease_in_quart(p);
                    pose.scale = (1.0 + 0.35 * e * a).max(0.05);
                    pose.rotation = 20.0 * e * a;
                }
            }
            Combo::SlipAndSlide1 => {
                slip_and_slide(&mut pose, u, a, 1.0);
            }
            Combo::SlipAndSlide2 => {
                slip_and_slide(&mut pose, u, a, -1.0);
            }
            Combo::PirateShip1 => {
                pose.scale = 1.0 + 0.22 * a;
                let rot = if u < 0.30 {
                    let p = u / 0.30;
                    if p < 0.40 {
                        -14.0 + 24.0 * ease_out(p / 0.40)
                    } else if p < 0.72 {
                        10.0 - 15.0 * ease_in_out_sine((p - 0.40) / 0.32)
                    } else {
                        -5.0 * (1.0 - ease_in_out_sine((p - 0.72) / 0.28))
                    }
                } else if u <= 0.82 {
                    let p = (u - 0.30) / 0.52;
                    3.0 * (p * TAU).sin()
                } else {
                    let p = (u - 0.82) / 0.18;
                    -10.0 * ease_in_quart(p)
                };
                pose.rotation = rot * a;
            }
        }
        pose
    }
}

/// A combo preset: which preset, how many seconds it spans, and how much.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Comboing {
    /// The combo preset.
    pub kind: Combo,
    /// Seconds the single-pass combo spans (`<= 0.0` spans the full clip length).
    pub seconds: f64,
    /// How much of it: `1.0` as designed, `0.0` still, `2.0` twice as much.
    pub amount: f64,
}

impl Comboing {
    /// Evaluates this combo once across its configured duration (defaulting to
    /// the full clip `length` when `seconds <= 0.0`), without looping.
    pub fn pose_at(self, local: f64, length: f64) -> Pose {
        if length <= 0.0 {
            return Pose::REST;
        }
        let span = if self.seconds > 0.0 {
            self.seconds.clamp(0.05_f64.min(length), length)
        } else {
            length
        };
        let u = (local / span).clamp(0.0, 1.0);
        self.kind.pose(u, self.amount)
    }
}

/// Snap-in from `start` with elastic overshoot to `overshoot`, settling at 0.
fn snap_in(p: f64, start: f64, overshoot: f64) -> f64 {
    if p < 0.60 {
        start + (overshoot - start) * ease_out(p / 0.60)
    } else {
        overshoot * (1.0 - ease_in_out_sine((p - 0.60) / 0.40))
    }
}

/// Standard CapCut rhythm: snap-in (`0..in_end`), calm hold, whip-out (`out_start..1`).
fn snap_hold_whip(
    u: f64,
    in_end: f64,
    out_start: f64,
    start: f64,
    overshoot: f64,
    end: f64,
) -> f64 {
    if u < in_end {
        snap_in(u / in_end, start, overshoot)
    } else if u <= out_start {
        0.0
    } else {
        end * ease_in_quart((u - out_start) / (1.0 - out_start))
    }
}

fn pendulum(u: f64, start: f64, overshoot: f64, drift: f64, exit: f64) -> f64 {
    if u < 0.25 {
        let p = u / 0.25;
        if p < 0.55 {
            start + (overshoot - start) * ease_out(p / 0.55)
        } else {
            overshoot * (1.0 - ease_in_out_sine((p - 0.55) / 0.45))
        }
    } else if u <= 0.82 {
        let p = (u - 0.25) / 0.57;
        drift * (p * TAU).sin()
    } else {
        exit * ease_in_quart((u - 0.82) / 0.18)
    }
}

fn double_bounce(u: f64, start: f64, b1: f64, b2: f64, exit: f64) -> f64 {
    if u < 0.25 {
        let p = u / 0.25;
        if p < 0.45 {
            start + (b1 - start) * ease_out(p / 0.45)
        } else if p < 0.75 {
            b1 + (b2 - b1) * ease_in_out_sine((p - 0.45) / 0.30)
        } else {
            b2 * (1.0 - ease_in_out_sine((p - 0.75) / 0.25))
        }
    } else if u <= 0.82 {
        0.0
    } else {
        exit * ease_in_quart((u - 0.82) / 0.18)
    }
}

fn distort(pose: &mut Pose, u: f64, a: f64, dir: f64) {
    if u < 0.20 {
        let p = u / 0.20;
        let dx = if p < 0.65 {
            0.25 - 0.28 * ease_out(p / 0.65)
        } else {
            -0.03 * (1.0 - ease_in_out_sine((p - 0.65) / 0.35))
        };
        pose.dx = dir * dx * a;
        pose.dy = -0.06 * a * (1.0 - ease_out_expo(p));
        pose.rotation = -dir * 7.0 * a * (1.0 - ease_out(p));
        pose.scale = 1.0 + (0.08 + 0.22 * (1.0 - ease_out_expo(p))) * a;
    } else if u <= 0.82 {
        let p = (u - 0.20) / 0.62;
        pose.dx = -dir * 0.015 * a * (p * PI).sin();
        pose.scale = 1.0 + 0.08 * a;
    } else {
        let p = (u - 0.82) / 0.18;
        let e = ease_in_quart(p);
        pose.dx = -dir * 0.25 * a * e;
        pose.dy = 0.06 * a * e;
        pose.rotation = dir * 7.0 * a * e;
        pose.scale = 1.0 + (0.08 + 0.14 * e) * a;
    }
}

fn spinning_top(pose: &mut Pose, u: f64, a: f64, dir: f64) {
    if u < 0.22 {
        let p = u / 0.22;
        let rot = if p < 0.65 {
            -180.0 + 186.0 * ease_out(p / 0.65)
        } else {
            6.0 * (1.0 - ease_in_out_sine((p - 0.65) / 0.35))
        };
        pose.rotation = dir * rot * a;
        pose.scale = 1.0 + (0.12 + 0.23 * (1.0 - ease_out_expo(p))) * a;
    } else if u <= 0.82 {
        pose.scale = 1.0 + 0.12 * a;
    } else {
        let p = (u - 0.82) / 0.18;
        let e = ease_in_quart(p);
        pose.rotation = dir * 180.0 * a * e;
        pose.scale = 1.0 + (0.12 + 0.23 * e) * a;
    }
}

fn fall(pose: &mut Pose, u: f64, a: f64, dir_x: f64, dir_y: f64) {
    pose.scale = 1.0 + 0.16 * a;
    let rot_mag = if dir_y > 0.0 { 10.0 } else { 14.0 };
    if u < 0.22 {
        let p = u / 0.22;
        let inv = 1.0 - ease_out(p);
        pose.dx = -dir_x * 0.18 * inv * a;
        pose.dy = -dir_y * 0.16 * inv * a;
        pose.rotation = -dir_x * rot_mag * inv * a;
    } else if u > 0.82 {
        let p = (u - 0.82) / 0.18;
        let e = ease_in_quart(p);
        pose.dx = dir_x * 0.24 * e * a;
        pose.dy = (0.12 + 0.14 * dir_y) * e * a;
        pose.rotation = dir_x * rot_mag * e * a;
    }
}

fn side_zoom(pose: &mut Pose, u: f64, a: f64, anchor_x: f64) {
    if u < 0.22 {
        let p = u / 0.22;
        let inv = 1.0 - ease_out(p);
        pose.scale = (1.0 + 0.35 * inv * a).max(0.05);
        pose.dx = anchor_x * 0.16 * inv * a;
    } else if u > 0.82 {
        let p = (u - 0.82) / 0.18;
        let e = ease_in_quart(p);
        pose.scale = (1.0 + 0.35 * e * a).max(0.05);
        pose.dx = anchor_x * 0.16 * e * a;
    }
}

fn yoyo(pose: &mut Pose, u: f64, a: f64, dir: f64) {
    let scale_delta = if u < 0.26 {
        let p = u / 0.26;
        if p < 0.40 {
            0.25 - 0.33 * ease_out(p / 0.40)
        } else if p < 0.72 {
            -0.08 + 0.13 * ease_in_out_sine((p - 0.40) / 0.32)
        } else {
            0.05 * (1.0 - ease_in_out_sine((p - 0.72) / 0.28))
        }
    } else if u <= 0.82 {
        0.0
    } else {
        let p = (u - 0.82) / 0.18;
        0.22 * ease_in_quart(p)
    };
    pose.scale = (1.0 + dir * scale_delta * a).max(0.05);
    if u < 0.26 {
        pose.rotation = -dir * 5.0 * (1.0 - ease_out(u / 0.26)) * a;
    } else if u > 0.82 {
        pose.rotation = dir * 5.0 * ease_in_quart((u - 0.82) / 0.18) * a;
    }
}

fn roll_in_out(pose: &mut Pose, u: f64, a: f64, dir: f64) {
    pose.scale = 1.0 + 0.16 * a;
    if u < 0.22 {
        let p = u / 0.22;
        pose.dx = dir * snap_in(p, -0.25, 0.03) * a;
        pose.rotation = dir * snap_in(p, -25.0, 3.0) * a;
    } else if u > 0.82 {
        let p = (u - 0.82) / 0.18;
        let e = ease_in_quart(p);
        pose.dx = dir * 0.25 * e * a;
        pose.rotation = dir * 25.0 * e * a;
    }
}

fn slip_and_slide(pose: &mut Pose, u: f64, a: f64, dir_x: f64) {
    if u < 0.20 {
        let p = u / 0.20;
        pose.dx = dir_x * snap_in(p, -0.30, 0.03) * a;
        pose.dy = snap_in(p, -0.22, 0.025) * a;
    } else if u > 0.82 {
        let p = (u - 0.82) / 0.18;
        let e = ease_in_quart(p);
        pose.dx = dir_x * 0.30 * e * a;
        pose.dy = 0.22 * e * a;
    }
}

fn ease_out(p: f64) -> f64 {
    1.0 - (1.0 - p).powi(3)
}

fn ease_out_expo(p: f64) -> f64 {
    if p <= 0.0 {
        0.0
    } else if p >= 1.0 {
        1.0
    } else {
        1.0 - (-10.0 * p).exp2()
    }
}

fn ease_in_quart(p: f64) -> f64 {
    p * p * p * p
}

fn ease_in_out_sine(p: f64) -> f64 {
    0.5 - 0.5 * (PI * p).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn names_read_back() {
        for kind in Combo::ALL {
            assert_eq!(Combo::parse(kind.name()), Some(kind));
        }
    }

    #[test]
    fn all_39_combo_presets_hit_expected_poses() {
        assert_eq!(Combo::ALL.len(), 39);

        assert!(close(Combo::Pendulum1.pose(0.0, 1.0).rotation, -8.0));
        assert!(close(Combo::Pendulum1.pose(0.25, 1.0).rotation, 0.0));
        assert!(close(Combo::Pendulum1.pose(0.5, 1.0).scale, 1.12));
        assert!(close(Combo::Pendulum1.pose(1.0, 1.0).rotation, -6.0));

        assert!(close(Combo::Pendulum2.pose(0.0, 1.0).rotation, 8.0));
        assert!(close(Combo::Pendulum2.pose(1.0, 1.0).rotation, 6.0));

        assert!(close(Combo::Zoom1.pose(0.0, 1.0).scale, 1.55));
        assert!(close(Combo::Zoom1.pose(0.5, 1.0).scale, 1.0));
        assert!(close(Combo::Zoom1.pose(1.0, 1.0).scale, 1.35));

        assert!(close(Combo::Zoom2.pose(0.0, 1.0).scale, 0.65));
        assert!(close(Combo::Zoom2.pose(0.5, 1.0).scale, 1.0));
        assert!(close(Combo::Zoom2.pose(1.0, 1.0).scale, 0.72));

        assert!(close(Combo::Bounce1.pose(0.0, 1.0).dy, -0.12));
        assert!(close(Combo::Bounce1.pose(1.0, 1.0).dy, 0.12));
        assert!(close(Combo::Bounce2.pose(0.0, 1.0).dy, 0.12));
        assert!(close(Combo::Bounce2.pose(1.0, 1.0).dy, -0.12));

        assert!(close(Combo::DistortLeft.pose(0.0, 1.0).dx, 0.25));
        assert!(close(Combo::DistortRight.pose(0.0, 1.0).dx, -0.25));

        assert!(close(Combo::Train1.pose(0.0, 1.0).dx, 0.45));
        assert!(close(Combo::Train2.pose(0.0, 1.0).dx, -0.45));
        assert!(close(Combo::Train3.pose(0.0, 1.0).dy, 0.45));
        assert!(close(Combo::Train4.pose(0.0, 1.0).dy, -0.45));

        assert!(close(Combo::SpinningTop.pose(0.0, 1.0).rotation, -180.0));
        assert!(close(Combo::SpinningTop2.pose(0.0, 1.0).rotation, 180.0));

        assert!(close(Combo::PanRight.pose(0.0, 1.0).dx, -0.15));
        assert!(close(Combo::PanRight.pose(1.0, 1.0).dx, 0.15));
        assert!(close(Combo::PanLeft.pose(0.0, 1.0).dx, 0.15));
        assert!(close(Combo::PanLeft.pose(1.0, 1.0).dx, -0.15));

        assert!(close(Combo::PirateShip1.pose(0.0, 1.0).rotation, -14.0));
        assert!(close(Combo::PirateShip1.pose(0.5, 1.0).scale, 1.22));

        assert_eq!(Combo::parse("zoom-impact"), Some(Combo::Zoom1));

        for kind in Combo::ALL {
            assert_eq!(kind.pose(0.0, 0.0), Pose::REST, "{kind:?} at amount 0");
            for step in 0..=10 {
                let p = kind.pose(step as f64 / 10.0, 1.0);
                assert!(p.scale > 0.0 && p.stretch_x > 0.0 && p.stretch_y > 0.0);
            }
        }
    }

    #[test]
    fn comboing_plays_once_without_looping() {
        let end_pose = Combo::Zoom1.pose(1.0, 1.0);
        let mid_pose = Combo::Zoom1.pose(0.5, 1.0);

        // Configured duration shorter than the clip plays once and holds at u = 1.0.
        let shorter = Comboing {
            kind: Combo::Zoom1,
            seconds: 1.0,
            amount: 1.0,
        };
        assert_eq!(shorter.pose_at(0.5, 3.0), mid_pose);
        assert_eq!(shorter.pose_at(1.0, 3.0), end_pose);
        assert_eq!(shorter.pose_at(2.0, 3.0), end_pose);
        assert_eq!(shorter.pose_at(3.0, 3.0), end_pose);

        // Zero duration defaults to the full clip length.
        let full = Comboing {
            kind: Combo::Zoom1,
            seconds: 0.0,
            amount: 1.0,
        };
        assert_eq!(full.pose_at(2.0, 4.0), mid_pose);
        assert_eq!(full.pose_at(4.0, 4.0), end_pose);

        // Duration longer than a trimmed clip fits to the clip length.
        let longer = Comboing {
            kind: Combo::Zoom1,
            seconds: 5.0,
            amount: 1.0,
        };
        assert_eq!(longer.pose_at(1.0, 2.0), mid_pose);
        assert_eq!(longer.pose_at(2.0, 2.0), end_pose);
        assert_eq!(longer.pose_at(0.0, 0.0), Pose::REST);
    }
}
