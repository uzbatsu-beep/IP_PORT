//! UI-observed scan lifecycle and rolling throughput; no scanner I/O.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Ready,
    Preparing,
    Scanning,
    Stopping,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RateEta {
    pub rate: Option<f64>,
    pub eta_seconds: Option<f64>,
}

#[derive(Default)]
pub struct ScanProgress {
    pub phase: Phase,
    started: Option<Instant>,
    observed_done: usize,
    samples: VecDeque<(Instant, usize)>,
}

impl ScanProgress {
    pub fn prepare(&mut self) {
        *self = Self {
            phase: Phase::Preparing,
            ..Self::default()
        };
    }

    pub fn begin(&mut self, now: Instant) {
        let stopping = self.phase == Phase::Stopping;
        *self = Self {
            phase: if stopping {
                Phase::Stopping
            } else {
                Phase::Scanning
            },
            started: Some(now),
            ..Self::default()
        };
    }

    pub fn stop(&mut self) {
        self.phase = Phase::Stopping;
    }

    pub fn finish(&mut self, phase: Phase) {
        *self = Self {
            phase,
            ..Self::default()
        };
    }

    /// At most one increment per event-drain batch. Time is measured when
    /// the UI receives completed probes, not when a socket finishes.
    pub fn observe(&mut self, now: Instant, done: usize) {
        if self.started.is_none() {
            return;
        }
        let delta = done.saturating_sub(self.observed_done);
        self.observed_done = self.observed_done.max(done);
        if delta > 0 {
            self.samples.push_back((now, delta));
        }
        while self
            .samples
            .front()
            .is_some_and(|(at, _)| now.saturating_duration_since(*at) >= WINDOW)
        {
            self.samples.pop_front();
        }
    }

    pub fn rate_eta(&self, now: Instant, done: usize, total: usize) -> RateEta {
        let rate = self.started.map(|started| {
            let seconds = now
                .saturating_duration_since(started)
                .min(WINDOW)
                .as_secs_f64();
            let count: usize = self
                .samples
                .iter()
                .filter(|(at, _)| now.saturating_duration_since(*at) < WINDOW)
                .map(|(_, delta)| delta)
                .sum();
            if seconds > 0.0 {
                count as f64 / seconds
            } else {
                0.0
            }
        });
        let eta_seconds = rate
            .filter(|rate| self.phase == Phase::Scanning && *rate > 0.0 && total > 0)
            .map(|rate| total.saturating_sub(done) as f64 / rate);
        RateEta { rate, eta_seconds }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolling_window_expires_old_batches_even_without_new_events() {
        let t = Instant::now();
        let mut progress = ScanProgress::default();
        progress.prepare();
        assert_eq!(progress.rate_eta(t, 0, 100).rate, None);
        progress.begin(t);
        assert_eq!(progress.rate_eta(t, 0, 100).eta_seconds, None);
        progress.observe(t + Duration::from_secs(1), 20);
        progress.observe(t + Duration::from_secs(3), 50);
        assert_eq!(
            progress.rate_eta(t + Duration::from_secs(5), 50, 100),
            RateEta {
                rate: Some(10.0),
                eta_seconds: Some(5.0),
            }
        );
        assert_eq!(
            progress.rate_eta(t + Duration::from_secs(6), 50, 100).rate,
            Some(6.0)
        );
        assert_eq!(
            progress.rate_eta(t + Duration::from_secs(8), 50, 100),
            RateEta {
                rate: Some(0.0),
                eta_seconds: None,
            }
        );
        progress.observe(t + Duration::from_secs(8), 50);
        assert!(progress.samples.is_empty());
    }

    #[test]
    fn warmup_duplicates_and_regression_do_not_inflate_rate() {
        let t = Instant::now();
        let mut progress = ScanProgress::default();
        progress.begin(t);
        let now = t + Duration::from_secs(2);
        progress.observe(now, 20);
        progress.observe(now, 20);
        progress.observe(now, 10);
        assert_eq!(
            progress.rate_eta(now, 20, 30),
            RateEta {
                rate: Some(10.0),
                eta_seconds: Some(1.0),
            }
        );
        assert_eq!(progress.rate_eta(now, 20, 0).eta_seconds, None);
        assert_eq!(progress.rate_eta(now, 30, 20).eta_seconds, Some(0.0));
        progress.observe(now, 25);
        assert_eq!(progress.rate_eta(now, 25, 30).rate, Some(12.5));
    }

    #[test]
    fn stop_terminal_and_restart_reset_estimates() {
        let t = Instant::now();
        let mut progress = ScanProgress::default();
        progress.prepare();
        progress.stop();
        progress.begin(t);
        assert_eq!(progress.phase, Phase::Stopping);
        let now = t + Duration::from_secs(1);
        progress.observe(now, 10);
        assert_eq!(
            progress.rate_eta(now, 10, 100),
            RateEta {
                rate: Some(10.0),
                eta_seconds: None,
            }
        );
        for phase in [Phase::Cancelled, Phase::Failed, Phase::Completed] {
            progress.finish(phase);
            assert_eq!(progress.phase, phase);
            assert_eq!(
                progress.rate_eta(now, 10, 100),
                RateEta {
                    rate: None,
                    eta_seconds: None,
                }
            );
        }
        progress.prepare();
        progress.begin(now);
        assert_eq!(progress.phase, Phase::Scanning);
        assert_eq!(progress.rate_eta(now, 0, 100).rate, Some(0.0));
    }
}
