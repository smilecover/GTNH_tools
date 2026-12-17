//! ServerUtilities 的主配置、客户端配置和权限组是三份不同的文件。
mod labels;
mod parse;
mod save;
mod value;

use anyhow::{Result, ensure};
pub use labels::group;
use std::{ops::Range, path::Path};
pub use value::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Main,
    Ranks,
    Client,
}

impl Source {
    pub fn file(self) -> &'static str {
        match self {
            Self::Main => "serverutilities/serverutilities.cfg",
            Self::Ranks => "serverutilities/server/ranks.txt",
            Self::Client => "serverutilities/client/serverutilities.cfg",
        }
    }
}

pub struct Field {
    pub group: String,
    pub key: String,
    pub kind: Value,
    pub original: String,
    pub draft: String,
    span: Range<usize>,
}

impl Field {
    pub fn label(&self) -> &str {
        labels::name(&self.group, &self.key)
    }

    pub fn changed(&self) -> bool {
        self.original != self.draft
    }
}

pub struct Document {
    source: Source,
    original: String,
    pub fields: Vec<Field>,
}

impl Document {
    pub fn groups(&self) -> Vec<String> {
        let mut groups = vec![];
        for field in &self.fields {
            if !groups.contains(&field.group) {
                groups.push(field.group.clone());
            }
        }
        groups
    }

    pub fn get(&self, group: &str, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|f| f.group == group && f.key == key)
            .map(|f| f.draft.as_str())
    }

    fn render(&self) -> Result<String> {
        let mut text = self.original.clone();
        for field in self.fields.iter().rev().filter(|f| f.changed()) {
            ensure!(
                field.kind.valid(&field.draft),
                "{} · {} 的取值无效。{}",
                field.group,
                field.label(),
                field.kind.hint()
            );
            text.replace_range(field.span.clone(), &field.draft);
        }
        Ok(text)
    }
}

#[derive(Default)]
pub struct Config {
    docs: Vec<Document>,
    pub warnings: Vec<String>,
}

impl Config {
    pub fn load(root: &Path) -> Self {
        let mut result = Self::default();
        for source in [Source::Main, Source::Ranks, Source::Client] {
            if source == Source::Client && root.join("server.properties").exists() {
                continue;
            }
            match save::read(root, source).and_then(|text| parse::document(source, text)) {
                Ok(doc) => result.docs.push(doc),
                Err(e) => result.warnings.push(format!("{}  ·  {e}", source.file())),
            }
        }
        result
    }

    pub fn doc(&self, source: Source) -> Option<&Document> {
        self.docs.iter().find(|doc| doc.source == source)
    }

    pub fn fields(&mut self, source: Source) -> &mut [Field] {
        self.docs
            .iter_mut()
            .find(|doc| doc.source == source)
            .map_or(&mut [], |d| d.fields.as_mut_slice())
    }

    pub fn changed(&self) -> bool {
        self.docs
            .iter()
            .any(|d| d.fields.iter().any(Field::changed))
    }

    pub fn enabled(&self, group: &str, key: &str) -> bool {
        self.doc(Source::Main).and_then(|d| d.get(group, key)) == Some("true")
    }

    pub fn loading(&mut self) -> Result<()> {
        let fields = self.fields(Source::Main);
        let keys = ["chunk_claiming", "chunk_loading"];
        ensure!(
            keys.iter().all(|k| fields
                .iter()
                .any(|f| f.group == "world" && f.key == *k && f.kind == Value::Bool)),
            "未找到完整的区块开关，请检查当前 SU 版本"
        );
        for field in fields
            .iter_mut()
            .filter(|f| f.group == "world" && keys.contains(&f.key.as_str()))
        {
            field.draft = "true".into();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
