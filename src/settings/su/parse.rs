use super::{Document, Field, Source, Value};
use anyhow::{Result, ensure};
use std::collections::HashSet;

/// 按行记录值的字节范围，保存时保留原注释、换行、缩进和未知配置。
pub fn document(source: Source, original: String) -> Result<Document> {
    let mut fields = vec![];
    let mut sections: Vec<String> = vec![];
    let mut seen = HashSet::new();
    let mut in_list = false;
    let mut offset = 0;
    for line in original.split_inclusive('\n') {
        offset += line.len();
        let body = line.trim_start_matches('\u{feff}').trim();
        if in_list {
            if body == ">" {
                in_list = false
            }
            continue;
        }
        if body.is_empty() || body.starts_with(['#', ';']) || body.starts_with("//") {
            continue;
        }
        let group = if source == Source::Ranks {
            if let Some(name) = body.strip_prefix('[').and_then(|s| s.split_once(']')) {
                sections = vec![name.0.trim().to_owned()];
                continue;
            }
            sections.join(".")
        } else {
            if body.ends_with('<') && !body.contains('=') {
                in_list = true;
                continue;
            }
            if body.starts_with('}') {
                ensure!(sections.pop().is_some(), "存在未配对的右括号");
                continue;
            }
            if let Some(name) = body.strip_suffix('{')
                && !name.contains('=')
            {
                sections.push(name.trim().into());
                continue;
            }
            sections.join(".")
        };
        if group.is_empty() {
            continue;
        }
        let sep = if source == Source::Ranks { ':' } else { '=' };
        let Some((left, right)) = line.split_once(sep) else {
            continue;
        };
        let (ty, key) = if source == Source::Ranks {
            ("rank", left.trim())
        } else if let Some(pair) = left.trim().split_once(':') {
            pair
        } else {
            continue;
        };
        let key = key.trim();
        let value = right.trim_start();
        let raw = value
            .split(['#', '/', ' ', '\t', '\n', '\r'])
            .next()
            .unwrap_or_default();
        let Some(kind) = Value::detect(ty, key, raw) else {
            continue;
        };
        ensure!(
            seen.insert((group.clone(), key.to_string())),
            "{group} 内 {key} 重复，已停止编辑该文件"
        );
        let start = offset - value.len();
        fields.push(Field {
            group,
            key: key.into(),
            kind,
            original: raw.into(),
            draft: raw.into(),
            span: start..start + raw.len(),
        });
    }
    ensure!(
        !in_list && (source == Source::Ranks || sections.is_empty()),
        "配置分组或列表未闭合"
    );
    ensure!(!fields.is_empty(), "未检测到支持的配置项");
    Ok(Document {
        source,
        original,
        fields,
    })
}
