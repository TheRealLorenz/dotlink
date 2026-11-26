use crate::{context::Context, expand, link};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use colored::Colorize;
use serde::Deserialize;

fn print_result(src: &str, dst: &Path, result: anyhow::Result<()>) {
    let (icon, message) = match result {
        Ok(()) => ("✓".green(), None),
        Err(e) => ("✘".red(), Some(e.to_string())),
    };
    print!("\t{icon} {} → {}", src.bold(), dst.display());
    if let Some(message) = message {
        print!(": {message}");
    }
    println!();
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum IntoVec<T> {
    Single(T),
    Multiple(Vec<T>),
}

impl<T> IntoVec<T> {
    fn as_vec(&self) -> Vec<&T> {
        match self {
            IntoVec::Single(x) => vec![x],
            IntoVec::Multiple(items) => items.iter().collect(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Entry {
    names: IntoVec<String>,
    to: String,
    rename: Option<IntoVec<String>>,
}

impl Entry {
    pub fn apply(&self, ctx: &Context) -> anyhow::Result<()> {
        let dst_dir = expand::tilde(PathBuf::from(&self.to))?;
        let src_names = self.names.as_vec();
        let dst_names = match &self.rename {
            Some(r) => r.as_vec(),
            None => src_names.clone(),
        };

        if dst_names.len() != src_names.len() {
            anyhow::bail!(
                "Rename field must have the same number of entries as files ({} != {})",
                src_names.len(),
                dst_names.len()
            );
        }

        for (src, dst) in src_names.into_iter().zip(dst_names) {
            let dst_path = dst_dir.join(dst);
            let result = link::symlink(src, &dst_path, ctx);
            print_result(src, &dst_path, result);
        }

        Ok(())
    }
}

pub type PresetsInner = HashMap<String, Vec<Entry>>;

#[derive(Debug, Deserialize)]
pub struct Presets {
    pub presets: PresetsInner,
}
