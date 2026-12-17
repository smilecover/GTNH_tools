use super::{
    http::{Object, Site},
    progress::Meter,
    transfer::active,
};
use anyhow::{Result, ensure};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    ops::Range,
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    thread,
    time::Duration,
};
use tempfile::NamedTempFile;

pub(super) const CHUNK: u64 = 8 * 1024 * 1024;
pub(super) const WORKERS: usize = 6;

pub(super) struct Pool<'a> {
    pub site: &'a dyn Site,
    pub object: &'a Object,
    pub cancel: &'a AtomicBool,
    pub chunk: u64,
}

#[derive(Default)]
struct State {
    next: AtomicU64,
    written: AtomicU64,
    stop: AtomicBool,
}

impl Pool<'_> {
    pub fn workers(&self) -> usize {
        WORKERS.min(self.object.total.div_ceil(self.chunk) as usize)
    }

    /// 返回 false 时所有写线程均已退出，由调用者丢弃临时文件并重新请求完整包。
    pub fn run(&self, tmp: &NamedTempFile, meter: &mut Meter<'_>) -> Result<bool> {
        let state = State::default();
        tmp.as_file().set_len(self.object.total)?;
        thread::scope(|scope| {
            let mut jobs = Vec::new();
            for _ in 0..self.workers() {
                let state = &state;
                jobs.push(scope.spawn(move || {
                    let result = self.worker(tmp, state);
                    if !matches!(result, Ok(true)) {
                        state.stop.store(true, Relaxed);
                    }
                    result
                }));
            }
            while jobs.iter().any(|j| !j.is_finished()) {
                meter.update(state.written.load(Relaxed));
                thread::sleep(Duration::from_millis(100));
            }
            for job in jobs {
                job.join()
                    .map_err(|_| anyhow::anyhow!("分片下载线程异常退出"))??;
            }
            active(self.cancel)?;
            if state.stop.load(Relaxed) {
                return Ok(false);
            }
            ensure!(
                state.written.load(Relaxed) == self.object.total,
                "分片数据不完整"
            );
            meter.update(self.object.total);
            Ok(true)
        })
    }

    fn worker(&self, tmp: &NamedTempFile, state: &State) -> Result<bool> {
        // reopen 让每个线程拥有独立的文件游标，避免 clone 句柄共享偏移量。
        let mut output = tmp.reopen()?;
        let mut buffer = vec![0; 256 * 1024];
        while !state.stop.load(Relaxed) {
            active(self.cancel)?;
            let start = state.next.fetch_add(self.chunk, Relaxed);
            if start >= self.object.total {
                return Ok(true);
            }
            let end = (start + self.chunk).min(self.object.total);
            output.seek(SeekFrom::Start(start))?;
            if !self.write_part(state, start..end, &mut output, &mut buffer)? {
                return Ok(false);
            }
        }
        Ok(false)
    }

    fn write_part(
        &self,
        state: &State,
        mut range: Range<u64>,
        file: &mut File,
        buffer: &mut [u8],
    ) -> Result<bool> {
        for attempt in 0..3 {
            if attempt > 0 {
                thread::sleep(Duration::from_millis(250 * attempt));
            }
            active(self.cancel)?;
            if state.stop.load(Relaxed) {
                return Ok(false);
            }
            let mut input = match self.object.part(self.site, range.clone()) {
                Ok(Some(response)) => response.into_reader(),
                Ok(None) => return Ok(false),
                Err(_) => continue,
            };
            while range.start < range.end {
                active(self.cancel)?;
                if state.stop.load(Relaxed) {
                    return Ok(false);
                }
                let limit = buffer.len().min((range.end - range.start) as usize);
                let n = match input.read(&mut buffer[..limit]) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => n,
                };
                file.write_all(&buffer[..n])?;
                range.start += n as u64;
                state.written.fetch_add(n as u64, Relaxed);
            }
            if range.is_empty() {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
