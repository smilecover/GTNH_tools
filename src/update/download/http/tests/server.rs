use super::WORKERS;
use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread,
    time::Duration,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Behavior {
    Parallel,
    Truncate,
    Changed,
    Ignore,
    Cancel,
}

pub(super) struct Server<'a> {
    pub bytes: &'a [u8],
    pub behavior: Behavior,
    pub cancel: &'a AtomicBool,
    pub requests: &'a Mutex<Vec<String>>,
}

impl Server<'_> {
    pub fn run<T>(&self, fetch: impl FnOnce(String) -> T) -> T {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let done = AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                while !done.load(Relaxed) {
                    if let Ok((mut stream, _)) = listener.accept() {
                        scope.spawn(move || {
                            stream.set_nonblocking(false).unwrap();
                            stream
                                .set_read_timeout(Some(Duration::from_secs(3)))
                                .unwrap();
                            // 客户端可能因取消或更换 ETag 提前关闭。
                            let _ = self.respond(&mut stream);
                        });
                    } else {
                        thread::sleep(Duration::from_millis(2));
                    }
                }
            });
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                fetch(format!(
                    "http://{}/pack.zip",
                    listener.local_addr().unwrap()
                ))
            }));
            done.store(true, Relaxed);
            result.unwrap_or_else(|e| std::panic::resume_unwind(e))
        })
    }

    fn respond(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        let mut range = "full".to_string();
        let mut conditional = false;
        for line in BufReader::new(&mut *stream).lines() {
            let line = line?;
            if line.is_empty() {
                break;
            }
            if let Some((key, value)) = line.split_once(':') {
                if key.eq_ignore_ascii_case("range") {
                    range = value.trim().into();
                }
                if key.eq_ignore_ascii_case("if-range") {
                    conditional = value.trim() == "\"v1\"";
                }
            }
        }
        self.requests.lock().unwrap().push(range.clone());
        let total = self.bytes.len();
        if range == "full" || self.behavior == Behavior::Ignore {
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n"
            )?;
            return stream.write_all(self.bytes);
        }
        let (left, right) = range
            .strip_prefix("bytes=")
            .unwrap()
            .split_once('-')
            .unwrap();
        let start = left.parse::<usize>().unwrap();
        let end = right.parse::<usize>().unwrap();
        let probe = range == "bytes=0-0";
        assert_eq!(conditional, !probe);
        if !probe && self.behavior == Behavior::Parallel {
            // 收齐第一批并发请求才发送数据，串行下载会在这里超时。
            let deadline = std::time::Instant::now() + Duration::from_secs(4);
            while self.requests.lock().unwrap().len() <= WORKERS {
                assert!(std::time::Instant::now() < deadline, "请求没有并发发出");
                thread::sleep(Duration::from_millis(5));
            }
        }
        if !probe && self.behavior == Behavior::Cancel {
            self.cancel.store(true, Relaxed);
        }
        let tag = if !probe && self.behavior == Behavior::Changed {
            "v2"
        } else {
            "v1"
        };
        write!(
            stream,
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{total}\r\nContent-Length: {}\r\nETag: \"{tag}\"\r\nConnection: close\r\n\r\n",
            end - start + 1
        )?;
        if self.behavior == Behavior::Truncate && !probe && start == 0 {
            thread::sleep(Duration::from_millis(60));
            return stream.write_all(&self.bytes[..65536]);
        }
        stream.write_all(&self.bytes[start..=end])
    }
}
