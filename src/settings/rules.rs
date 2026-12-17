use super::{Page, Switch};

fn option(title: &str, file: &str, key: &str) -> Switch {
    Switch {
        title: title.into(),
        file: file.into(),
        key: key.into(),
        value: None,
    }
}

pub fn discover(page: &Page) -> Vec<Switch> {
    let mut switches = vec![
        option(
            "污染机制",
            "config/GregTech/Pollution.cfg",
            "\"Activate Pollution\"",
        ),
        option(
            "污染机制（旧版）",
            "config/GregTech/GregTech.cfg",
            "EnablePollution",
        ),
        option(
            "污染雾效",
            "config/GregTech/Client.cfg",
            "renderPollutionFog",
        ),
        option(
            "污染粒子",
            "config/GregTech/Client.cfg",
            "renderDirtParticles",
        ),
    ];
    // 只识别同一段里能明确对应文件与布尔键的规则。其他内容留在指南里阅读。
    for line in &page.lines {
        let line = line.replace('\\', "/");
        let Some(start) = line.find("config/") else {
            continue;
        };
        let Some(end) = line[start..].find(".cfg") else {
            continue;
        };
        let file = &line[start..start + end + 4];
        if file.len() > 140
            || file.contains("..")
            || !file
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "/_-. ".contains(c))
        {
            continue;
        }
        let rest = &line[start + end + 4..];
        if rest.contains(".cfg") {
            continue;
        }
        for segment in rest.split("B:").skip(1) {
            let Some((key, value)) = segment.split_once('=') else {
                continue;
            };
            let key = key.trim();
            if key.is_empty()
                || key.len() > 110
                || !(value.trim().starts_with("true") || value.trim().starts_with("false"))
            {
                continue;
            }
            if switches
                .iter()
                .any(|s| s.key == key && s.file.eq_ignore_ascii_case(file))
            {
                continue;
            }
            switches.push(option(key.trim_matches('"'), file, key));
            if switches.len() >= 60 {
                return switches;
            }
        }
    }
    switches
}
