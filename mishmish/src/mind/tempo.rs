//! The beats of a minute, from the beats as they are heard.

#[derive(Default)]
pub struct Tempo {
    heard: Vec<f64>,
}

impl Tempo {
    pub fn clear(&mut self) {
        self.heard.clear();
    }

    /// A beat at `now`. The tempo, once enough of them agree on one.
    pub fn beat(&mut self, now: f64) -> Option<f32> {
        if self.heard.last().is_some_and(|last| now - last > 4.0) {
            self.heard.clear();
        }
        if self.heard.last().is_some_and(|last| now - last < 0.15) {
            return None;
        }
        self.heard.push(now);
        if self.heard.len() > 24 {
            self.heard.remove(0);
        }
        if self.heard.len() < 9 {
            return None;
        }
        // Half and double steps are the same dance: all into one octave.
        let mut steps: Vec<f64> = self.heard.windows(2).map(|w| octave(w[1] - w[0])).collect();
        steps.sort_by(f64::total_cmp);
        let middle = steps[steps.len() / 2];
        let agree: Vec<f64> = steps.iter().copied().filter(|s| (s / middle - 1.0).abs() < 0.08).collect();
        (agree.len() * 2 > steps.len()).then(|| (60.0 / (agree.iter().sum::<f64>() / agree.len() as f64)) as f32)
    }
}

/// Between 75 and 150 beats a minute.
fn octave(mut step: f64) -> f64 {
    while step > 0.8 {
        step /= 2.0;
    }
    while step <= 0.4 {
        step *= 2.0;
    }
    step
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_finds_the_tempo_though_some_beats_are_missing() {
        let mut tempo = Tempo::default();
        let beats = (0..40).filter(|n| n % 7 != 3).map(|n| 100.0 + n as f64 * 0.5 + if n % 2 == 0 { 0.012 } else { 0.0 });
        let last = beats.filter_map(|at| tempo.beat(at)).last().unwrap();
        assert!((last - 120.0).abs() < 3.0, "{last}");
    }

    #[test]
    fn talk_has_none() {
        let mut dice = crate::geom::Dice::new(5);
        let (mut tempo, mut at, mut found) = (Tempo::default(), 0.0, 0);
        for _ in 0..300 {
            at += dice.between(0.16, 3.0) as f64;
            found += tempo.beat(at).is_some() as u32;
        }
        assert!(found < 60, "{found}");
    }
}
