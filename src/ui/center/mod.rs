mod catalog;
mod follow;
mod guides;
mod jobs;
mod manage;
mod su;
mod switches;
#[cfg(test)]
mod tests;
mod view;

use super::theme;
use crate::{
    addons::{self, Asset, Installed},
    settings,
    wiki::Catalog,
};
use std::{
    path::{Path, PathBuf},
    thread::JoinHandle,
    time::Instant,
};

pub(super) struct Hub {
    root: PathBuf,
    tab: usize,
    topic: usize,
    article: String,
    query: String,
    catalog: Catalog,
    switches: Vec<settings::Switch>,
    records: Vec<Installed>,
    files: Vec<Asset>,
    automatic: bool,
    messages: Vec<String>,
    config_status: String,
    error: String,
    job: Option<JoinHandle<anyhow::Result<jobs::Output>>>,
    refresh: Option<JoinHandle<Catalog>>,
    next_sync: Instant,
    pending_check: bool,
    su: Option<su::Editor>,
}

impl Hub {
    pub(super) fn open(root: &Path) -> Self {
        let mut hub = Self::new(root, Catalog::load());
        hub.reload();
        hub.sync(false);
        hub.pending_check = !hub.records.is_empty();
        hub
    }

    fn new(root: &Path, catalog: Catalog) -> Self {
        Self {
            root: root.into(),
            tab: 0,
            topic: 0,
            article: String::new(),
            query: String::new(),
            switches: settings::list(root, &catalog.pages[2]),
            catalog,
            records: vec![],
            files: vec![],
            automatic: false,
            messages: vec![],
            config_status: String::new(),
            error: String::new(),
            job: None,
            refresh: None,
            next_sync: Instant::now() + std::time::Duration::from_secs(43200),
            pending_check: false,
            su: None,
        }
    }

    fn reload(&mut self) {
        match addons::installed(&self.root) {
            Ok(records) => self.records = records,
            Err(e) => self.error = format!("{e:#}"),
        }
    }
}
