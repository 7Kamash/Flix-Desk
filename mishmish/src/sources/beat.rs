//! Beats, from nothing but how loud it is at the moment.

/// Fed with the level (0 to 1) every hundredth of a second or so.
#[derive(Default)]
pub struct Beats {
    slow: f32,
    fast: f32,
    /// How much it usually jumps.
    usual: f32,
    last: f64,
    up: bool,
}

impl Beats {
    /// The strength of a beat, if there is one just now.
    pub fn hear(&mut self, level: f32, now: f64, step: f32) -> Option<f32> {
        let to = |time: f32| 1.0 - (-step / time).exp();
        self.fast += (level - self.fast) * to(if level > self.fast { 0.004 } else { 0.06 });
        self.slow += (level - self.slow) * to(0.35);
        let jump = (self.fast - self.slow).max(0.0);
        self.usual += (jump - self.usual) * to(1.5);
        let up = jump > 0.03 + self.usual * 1.35;
        let new = up && !self.up && now - self.last > 0.24;
        self.up = up;
        if !new {
            return None;
        }
        self.last = now;
        Some((jump / (self.slow + 0.05)).clamp(0.1, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(level: impl Fn(f64) -> f32, secs: f64) -> Vec<f64> {
        let (mut beats, mut now, mut all) = (Beats::default(), 0.0, Vec::new());
        while now < secs {
            all.extend(beats.hear(level(now), now, 0.01).map(|_| now));
            now += 0.01;
        }
        all
    }

    #[test]
    fn a_drum_is_heard_through_the_rest_of_the_song() {
        let step = 60.0 / 124.0;
        let song = |t: f64| 0.3 + 0.05 * (t * 3.1).sin() as f32 + 0.5 * (-(t % step) as f32 / 0.07).exp();
        let all = heard(song, 20.0);
        let right = all.windows(2).filter(|w| ((w[1] - w[0]) / step - 1.0).abs() < 0.08).count();
        assert!((35..=43).contains(&all.len()) && right > 32, "{} beats, {right} right", all.len());
    }

    #[test]
    fn silence_and_a_tone_have_none() {
        assert!(heard(|_| 0.0, 10.0).is_empty());
        assert!(heard(|_| 0.6, 10.0).len() <= 1);
    }
}
