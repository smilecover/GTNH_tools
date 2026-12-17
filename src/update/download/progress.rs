use super::Source;
use std::time::{Duration, Instant};

pub(super) struct Meter<'a> {
    report: &'a dyn Fn(&str),
    mode: String,
    total: u64,
    last: Instant,
    previous: u64,
    speed: f64,
}

impl<'a> Meter<'a> {
    pub fn new(source: Source, workers: usize, total: u64, report: &'a dyn Fn(&str)) -> Self {
        let mode = if workers == 1 {
            "单连接".into()
        } else {
            format!("{workers} 线程分片")
        };
        let mode = format!("{} · {mode}", source.label());
        report(&format!("{mode}  正在下载…"));
        Self {
            report,
            mode,
            total,
            last: Instant::now(),
            previous: 0,
            speed: 0.,
        }
    }

    pub fn update(&mut self, bytes: u64) {
        let elapsed = self.last.elapsed();
        if self.previous == self.total
            || (elapsed < Duration::from_millis(300) && bytes != self.total)
        {
            return;
        }
        let current = (bytes - self.previous) as f64 / elapsed.as_secs_f64().max(0.01);
        self.speed = if self.previous == 0 {
            current
        } else {
            self.speed * 0.7 + current * 0.3
        };
        self.previous = bytes;
        self.last = Instant::now();
        (self.report)(&format!(
            "{}  ·  {}%    {} / {} MB    {:.1} MB/s",
            self.mode,
            bytes * 100 / self.total,
            bytes / 1_000_000,
            self.total / 1_000_000,
            self.speed / 1e6
        ));
    }
}
