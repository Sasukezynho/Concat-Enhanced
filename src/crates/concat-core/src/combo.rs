// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! Rhythmic 2D combo animation presets (`Combo`, `Comboing`), kept in their
//! own module for clean fork maintenance.

use crate::motion::Pose;

/// A preset move spanning a clip's whole length, modeled after CapCut-style
/// rhythmic 2D combo animations: high-velocity snap-in with elastic overshoot
/// (0%–22%), calm hold/micro-drift in the middle (22%–82%), and rapid whip-out
/// at the end (82%–100%).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Combo {
    /// Smooth pendulum tilt (`-8deg -> +4deg -> 0deg` in the first 25%, subtle
    /// `±1.5deg` hold in the middle, `-6deg` exit at the end) with `1.12x`
    /// base scale so no black corners appear.
    Pendulum1,
    /// Mirror of [`Combo::Pendulum1`]: `+8deg -> -4deg -> 0deg` entrance,
    /// subtle `∓1.5deg` middle hold, `+6deg` exit.
    Pendulum2,
    /// Snaps in from `1.55x -> 0.96x -> 1.0x` (first 20%), holds steady at
    /// `1.0x` (20%–82%), then punches in rapidly `1.0x -> 1.35x` in the final
    /// 18%.
    Zoom1,
    /// Snaps out from `0.65x -> 1.04x -> 1.0x` (first 20%), holds steady, then
    /// shrinks `1.0x -> 0.72x` in the final 18%.
    Zoom2,
    /// Drops from above (`-12% Y`) with an elastic vertical bounce
    /// (`+4% Y -> -1.5% Y -> 0%`) in the first 25%, holds steady, and drops
    /// down (`+12% Y`) in the final 18%, keeping `1.14x` base scale.
    Bounce1,
    /// Fast diagonal whip-in from right with `-7deg` tilt and `1.30x` scale
    /// snapping to `0deg` / `1.08x`, subtle drift, then whips out left with
    /// `+7deg` tilt at the end.
    DistortLeft,
    /// High-speed horizontal whip-in from right (`+45% X -> -4% X -> 0%`) in
    /// the first 18%, stays dead-still in the middle, and whips out fast to
    /// the left (`-45% X`) in the final 18%.
    Train1,
    /// Fast `180deg` clockwise spin-in (`-180deg -> +6deg -> 0deg`) with
    /// `1.35x -> 1.12x` scale in the first 22%, holds steady, and spins out
    /// `+180deg` in the final 18%.
    SpinningTop,
}

impl Combo {
    /// Every combo preset, in the order the picker lists them.
    pub const ALL: [Combo; 8] = [
        Combo::Pendulum1,
        Combo::Pendulum2,
        Combo::Zoom1,
        Combo::Zoom2,
        Combo::Bounce1,
        Combo::DistortLeft,
        Combo::Train1,
        Combo::SpinningTop,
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
                let rot = if u < 0.25 {
                    let p = u / 0.25;
                    if p < 0.55 {
                        -8.0 + 12.0 * ease_out(p / 0.55)
                    } else {
                        4.0 * (1.0 - ease_in_out_sine((p - 0.55) / 0.45))
                    }
                } else if u <= 0.82 {
                    let p = (u - 0.25) / 0.57;
                    1.5 * (p * std::f64::consts::TAU).sin()
                } else {
                    let p = (u - 0.82) / 0.18;
                    -6.0 * ease_in_quart(p)
                };
                pose.rotation = rot * a;
            }
            Combo::Pendulum2 => {
                pose.scale = 1.0 + 0.12 * a;
                let rot = if u < 0.25 {
                    let p = u / 0.25;
                    if p < 0.55 {
                        8.0 - 12.0 * ease_out(p / 0.55)
                    } else {
                        -4.0 * (1.0 - ease_in_out_sine((p - 0.55) / 0.45))
                    }
                } else if u <= 0.82 {
                    let p = (u - 0.25) / 0.57;
                    -1.5 * (p * std::f64::consts::TAU).sin()
                } else {
                    let p = (u - 0.82) / 0.18;
                    6.0 * ease_in_quart(p)
                };
                pose.rotation = rot * a;
            }
            Combo::Zoom1 => {
                let delta = if u < 0.20 {
                    let p = u / 0.20;
                    if p < 0.60 {
                        0.55 - 0.59 * ease_out(p / 0.60)
                    } else {
                        -0.04 * (1.0 - ease_in_out_sine((p - 0.60) / 0.40))
                    }
                } else if u <= 0.82 {
                    0.0
                } else {
                    let p = (u - 0.82) / 0.18;
                    0.35 * ease_in_quart(p)
                };
                pose.scale = (1.0 + delta * a).max(0.05);
            }
            Combo::Zoom2 => {
                let delta = if u < 0.20 {
                    let p = u / 0.20;
                    if p < 0.60 {
                        -0.35 + 0.39 * ease_out(p / 0.60)
                    } else {
                        0.04 * (1.0 - ease_in_out_sine((p - 0.60) / 0.40))
                    }
                } else if u <= 0.82 {
                    0.0
                } else {
                    let p = (u - 0.82) / 0.18;
                    -0.28 * ease_in_quart(p)
                };
                pose.scale = (1.0 + delta * a).max(0.05);
            }
            Combo::Bounce1 => {
                pose.scale = 1.0 + 0.14 * a;
                let dy = if u < 0.25 {
                    let p = u / 0.25;
                    if p < 0.45 {
                        -0.12 + 0.16 * ease_out(p / 0.45)
                    } else if p < 0.75 {
                        0.04 - 0.055 * ease_in_out_sine((p - 0.45) / 0.30)
                    } else {
                        -0.015 * (1.0 - ease_in_out_sine((p - 0.75) / 0.25))
                    }
                } else if u <= 0.82 {
                    0.0
                } else {
                    let p = (u - 0.82) / 0.18;
                    0.12 * ease_in_quart(p)
                };
                pose.dy = dy * a;
            }
            Combo::DistortLeft => {
                if u < 0.20 {
                    let p = u / 0.20;
                    let dx = if p < 0.65 {
                        0.25 - 0.28 * ease_out(p / 0.65)
                    } else {
                        -0.03 * (1.0 - ease_in_out_sine((p - 0.65) / 0.35))
                    };
                    pose.dx = dx * a;
                    pose.dy = -0.06 * a * (1.0 - ease_out_expo(p));
                    pose.rotation = -7.0 * a * (1.0 - ease_out(p));
                    pose.scale = 1.0 + (0.08 + 0.22 * (1.0 - ease_out_expo(p))) * a;
                } else if u <= 0.82 {
                    let p = (u - 0.20) / 0.62;
                    pose.dx = -0.015 * a * (p * std::f64::consts::PI).sin();
                    pose.scale = 1.0 + 0.08 * a;
                } else {
                    let p = (u - 0.82) / 0.18;
                    let e = ease_in_quart(p);
                    pose.dx = -0.25 * a * e;
                    pose.dy = 0.06 * a * e;
                    pose.rotation = 7.0 * a * e;
                    pose.scale = 1.0 + (0.08 + 0.14 * e) * a;
                }
            }
            Combo::Train1 => {
                let dx = if u < 0.18 {
                    let p = u / 0.18;
                    if p < 0.60 {
                        0.45 - 0.49 * ease_out(p / 0.60)
                    } else {
                        -0.04 * (1.0 - ease_in_out_sine((p - 0.60) / 0.40))
                    }
                } else if u <= 0.82 {
                    0.0
                } else {
                    let p = (u - 0.82) / 0.18;
                    -0.45 * ease_in_quart(p)
                };
                pose.dx = dx * a;
            }
            Combo::SpinningTop => {
                if u < 0.22 {
                    let p = u / 0.22;
                    let rot = if p < 0.65 {
                        -180.0 + 186.0 * ease_out(p / 0.65)
                    } else {
                        6.0 * (1.0 - ease_in_out_sine((p - 0.65) / 0.35))
                    };
                    pose.rotation = rot * a;
                    pose.scale = 1.0 + (0.12 + 0.23 * (1.0 - ease_out_expo(p))) * a;
                } else if u <= 0.82 {
                    pose.scale = 1.0 + 0.12 * a;
                } else {
                    let p = (u - 0.82) / 0.18;
                    let e = ease_in_quart(p);
                    pose.rotation = 180.0 * a * e;
                    pose.scale = 1.0 + (0.12 + 0.23 * e) * a;
                }
            }
        }
        pose
    }
}

/// A combo preset: which preset, how many seconds a lap takes, and how much.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Comboing {
    /// The combo preset.
    pub kind: Combo,
    /// Seconds a lap takes (`0.0` spans the full clip length).
    pub seconds: f64,
    /// How much of it: `1.0` as designed, `0.0` still, `2.0` twice as much.
    pub amount: f64,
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
    0.5 - 0.5 * (std::f64::consts::PI * p).cos()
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
    fn combo_presets_hit_expected_poses() {
        assert!(close(Combo::Pendulum1.pose(0.0, 1.0).rotation, -8.0));
        assert!(close(Combo::Pendulum1.pose(0.25, 1.0).rotation, 0.0));
        assert!(close(Combo::Pendulum1.pose(0.5, 1.0).scale, 1.12));
        assert!(close(Combo::Pendulum1.pose(1.0, 1.0).rotation, -6.0));

        assert!(close(Combo::Pendulum2.pose(0.0, 1.0).rotation, 8.0));
        assert!(close(Combo::Pendulum2.pose(0.25, 1.0).rotation, 0.0));
        assert!(close(Combo::Pendulum2.pose(0.5, 1.0).scale, 1.12));
        assert!(close(Combo::Pendulum2.pose(1.0, 1.0).rotation, 6.0));

        assert!(close(Combo::Zoom1.pose(0.0, 1.0).scale, 1.55));
        assert!(close(Combo::Zoom1.pose(0.5, 1.0).scale, 1.0));
        assert!(close(Combo::Zoom1.pose(1.0, 1.0).scale, 1.35));

        assert!(close(Combo::Zoom2.pose(0.0, 1.0).scale, 0.65));
        assert!(close(Combo::Zoom2.pose(0.5, 1.0).scale, 1.0));
        assert!(close(Combo::Zoom2.pose(1.0, 1.0).scale, 0.72));

        assert!(close(Combo::Bounce1.pose(0.0, 1.0).dy, -0.12));
        assert!(close(Combo::Bounce1.pose(0.5, 1.0).dy, 0.0));
        assert!(close(Combo::Bounce1.pose(0.5, 1.0).scale, 1.14));
        assert!(close(Combo::Bounce1.pose(1.0, 1.0).dy, 0.12));

        assert!(close(Combo::DistortLeft.pose(0.0, 1.0).dx, 0.25));
        assert!(close(Combo::DistortLeft.pose(0.0, 1.0).rotation, -7.0));
        assert!(close(Combo::DistortLeft.pose(0.0, 1.0).scale, 1.30));
        assert!(close(Combo::DistortLeft.pose(0.20, 1.0).scale, 1.08));
        assert!(close(Combo::DistortLeft.pose(1.0, 1.0).rotation, 7.0));

        assert!(close(Combo::Train1.pose(0.0, 1.0).dx, 0.45));
        assert!(close(Combo::Train1.pose(0.5, 1.0).dx, 0.0));
        assert!(close(Combo::Train1.pose(1.0, 1.0).dx, -0.45));

        assert!(close(Combo::SpinningTop.pose(0.0, 1.0).rotation, -180.0));
        assert!(close(Combo::SpinningTop.pose(0.0, 1.0).scale, 1.35));
        assert!(close(Combo::SpinningTop.pose(0.5, 1.0).rotation, 0.0));
        assert!(close(Combo::SpinningTop.pose(0.5, 1.0).scale, 1.12));
        assert!(close(Combo::SpinningTop.pose(1.0, 1.0).rotation, 180.0));

        assert_eq!(Combo::parse("zoom-impact"), Some(Combo::Zoom1));

        for kind in Combo::ALL {
            assert_eq!(kind.pose(0.0, 0.0), Pose::REST, "{kind:?} at amount 0");
        }
    }
}
