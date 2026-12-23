//! Time for compositions: one integer unit that every common frame rate and
//! audio sample rate divides exactly, so an edit never drifts by rounding.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Ticks in one second. This is the "flick": 24, 25, 30, 50, 60, 90, 120 fps,
/// the NTSC rates (multiples of 1000/1001) and 44.1 / 48 / 96 kHz audio all
/// divide it with no remainder.
pub const TICKS_PER_SECOND: i64 = 705_600_000;

/// A point in time or a length of time, in ticks.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    Serialize,
    Deserialize,
    JsonSchema,
)]
#[serde(transparent)]
pub struct Time(pub i64);

impl Time {
    pub const ZERO: Time = Time(0);

    pub const fn from_millis(ms: i64) -> Time {
        Time(ms * (TICKS_PER_SECOND / 1000))
    }

    pub const fn from_secs(s: i64) -> Time {
        Time(s * TICKS_PER_SECOND)
    }

    /// Whole milliseconds, rounded down.
    pub const fn as_millis(self) -> i64 {
        self.0 / (TICKS_PER_SECOND / 1000)
    }

    pub const fn ticks(self) -> i64 {
        self.0
    }
}

/// Frames per second as a fraction, so 29.97 is exactly 30000/1001.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FrameRate {
    pub num: u32,
    pub den: u32,
}

impl FrameRate {
    pub const fn whole(fps: u32) -> FrameRate {
        FrameRate { num: fps, den: 1 }
    }

    /// Ticks in one frame, or `None` when the rate is zero, above 240 fps, or
    /// does not divide the tick base exactly.
    pub fn frame_ticks(self) -> Option<i64> {
        if self.num == 0 || self.den == 0 || u64::from(self.num) > 240 * u64::from(self.den) {
            return None;
        }
        let total = i128::from(TICKS_PER_SECOND) * i128::from(self.den);
        let num = i128::from(self.num);
        if total % num != 0 {
            return None;
        }
        i64::try_from(total / num).ok()
    }

    /// The time of frame `n`.
    pub fn time_of(self, n: i64) -> Option<Time> {
        self.frame_ticks()?.checked_mul(n).map(Time)
    }

    /// The frame index of `t`, when `t` sits exactly on the frame grid.
    pub fn frame_of(self, t: Time) -> Option<i64> {
        let step = self.frame_ticks()?;
        (t.0 % step == 0).then_some(t.0 / step)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_rates_divide_the_tick_base_exactly() {
        for fps in [24, 25, 30, 50, 60, 90, 120] {
            assert!(FrameRate::whole(fps).frame_ticks().is_some(), "{fps} fps");
        }
        for num in [24_000, 30_000, 60_000] {
            let ntsc = FrameRate { num, den: 1001 };
            assert!(ntsc.frame_ticks().is_some(), "{num}/1001");
        }
        for hz in [44_100, 48_000, 96_000] {
            assert_eq!(TICKS_PER_SECOND % hz, 0, "{hz} Hz");
        }
    }

    #[test]
    fn bad_rates_are_refused() {
        assert_eq!(FrameRate { num: 0, den: 1 }.frame_ticks(), None);
        assert_eq!(FrameRate { num: 30, den: 0 }.frame_ticks(), None);
        assert_eq!(FrameRate::whole(241).frame_ticks(), None);
        // 7 fps does divide the base; 11 does not.
        assert!(FrameRate::whole(7).frame_ticks().is_some());
        assert_eq!(FrameRate::whole(11).frame_ticks(), None);
    }

    #[test]
    fn frames_and_time_round_trip() {
        let ntsc = FrameRate {
            num: 30_000,
            den: 1001,
        };
        let t = ntsc.time_of(1799).unwrap();
        assert_eq!(ntsc.frame_of(t), Some(1799));
        assert_eq!(ntsc.frame_of(Time(t.0 + 1)), None);
        assert_eq!(Time::from_secs(2).as_millis(), 2000);
        assert_eq!(Time::from_millis(1500).ticks(), TICKS_PER_SECOND * 3 / 2);
    }

    #[test]
    fn six_hours_stays_inside_the_range_javascript_reads_exactly() {
        assert!(Time::from_secs(6 * 3600).ticks() < (1_i64 << 53));
    }
}
