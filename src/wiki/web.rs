use anyhow::{Context, Result, ensure};
use std::{io::Read, time::Duration};
use url::Url;

pub fn url(link: &str) -> Option<Url> {
    let url = Url::parse(link).ok()?;
    (url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.domain().is_some())
    .then_some(url)
}

/// 限定工具主动请求的站点。维基上的普通外链只能由用户在浏览器中打开。
pub fn fetch(link: &str, limit: u64) -> Result<Vec<u8>> {
    let mut target = url(link).context("无效的 HTTPS 地址")?;
    let timeout = if limit > 10_000_000 { 180 } else { 18 };
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(7))
        .timeout(Duration::from_secs(timeout))
        .user_agent("GTNH-Tools/1.0 (desktop wiki reader)")
        .build();
    for _ in 0..6 {
        let host = target.domain().unwrap_or_default();
        ensure!(
            matches!(
                host,
                "gtnh.huijiwiki.com"
                    | "www.gtnewhorizons.com"
                    | "downloads.gaytnh.com"
                    | "wiki.gtnewhorizons.com"
                    | "github.com"
                    | "api.github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
                    | "api.modrinth.com"
                    | "cdn.modrinth.com"
            ),
            "无法自动访问该网站，请打开项目页手动下载"
        );
        let response = agent.get(target.as_str()).call().map_err(|e| match e {
            ureq::Error::Status(code, _) => anyhow::anyhow!("{host} 返回 HTTP {code}"),
            _ => anyhow::anyhow!("连接 {host} 失败，请检查网络"),
        })?;
        if (300..400).contains(&response.status()) {
            target = target.join(response.header("Location").context("重定向缺少地址")?)?;
            ensure!(url(target.as_str()).is_some(), "不支持该重定向");
            continue;
        }
        ensure!(response.status() == 200, "服务器未返回完整文件");
        let mut bytes = Vec::new();
        response
            .into_reader()
            .take(limit + 1)
            .read_to_end(&mut bytes)?;
        ensure!(bytes.len() as u64 <= limit, "文件过大，已停止下载");
        return Ok(bytes);
    }
    anyhow::bail!("网站重定向次数过多")
}
