//! 范围采用 Rust 的半开区间，在 HTTP 边界才转换成包含末尾的区间。
use super::Pack;
use anyhow::{Context, Result};
use std::{ops::Range, time::Duration};
use ureq::Response;

#[cfg(test)]
mod tests;

pub(super) trait Site: Sync {
    fn get(&self, range: Option<Range<u64>>, etag: Option<&str>) -> Result<Response>;
}

pub(super) struct Client {
    agent: ureq::Agent,
    url: String,
}

impl Client {
    pub fn new(pack: &Pack) -> Self {
        let agent = ureq::AgentBuilder::new()
            .redirects(0)
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(25))
            .max_idle_connections_per_host(super::parallel::WORKERS)
            .user_agent("GTNH-Tools/1.0")
            .build();
        Self {
            agent,
            url: pack.url(),
        }
    }
}

impl Site for Client {
    fn get(&self, range: Option<Range<u64>>, etag: Option<&str>) -> Result<Response> {
        let mut request = self.agent.get(&self.url).set("Accept-Encoding", "identity");
        if let Some(range) = range {
            request = request.set("Range", &format!("bytes={}-{}", range.start, range.end - 1));
        }
        if let Some(tag) = etag {
            request = request.set("If-Range", tag);
        }
        request.call().context("无法下载，请检查网络或切换下载站")
    }
}

pub(super) fn length(response: &Response) -> Option<u64> {
    response.header("Content-Length")?.parse().ok()
}

pub(super) struct Object {
    pub total: u64,
    etag: String,
}

impl Object {
    pub fn probe(response: &Response) -> Option<Self> {
        let total = response
            .header("Content-Range")?
            .strip_prefix("bytes 0-0/")?
            .parse()
            .ok()?;
        let tag = response.header("ETag")?;
        // 弱 ETag 不能保证不同请求返回的文件逐字节一致。
        if tag.len() < 2 || !tag.starts_with('"') || !tag.ends_with('"') {
            return None;
        }
        let object = Self {
            total,
            etag: tag.into(),
        };
        object.matches(response, &(0..1)).then_some(object)
    }

    pub fn part(&self, site: &dyn Site, range: Range<u64>) -> Result<Option<Response>> {
        let response = site.get(Some(range.clone()), Some(&self.etag))?;
        Ok(self.matches(&response, &range).then_some(response))
    }

    fn matches(&self, response: &Response, range: &Range<u64>) -> bool {
        let expected = format!("bytes {}-{}/{}", range.start, range.end - 1, self.total);
        response.status() == 206
            && response.header("Content-Range") == Some(expected.as_str())
            && response.header("ETag") == Some(self.etag.as_str())
            && response
                .header("Content-Encoding")
                .is_none_or(|e| e.eq_ignore_ascii_case("identity"))
            && length(response) == Some(range.end - range.start)
    }
}
