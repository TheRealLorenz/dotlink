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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    fn setup_ctx() -> (tempfile::TempDir, Context, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let dst = dir.path().join("dst");
        std::fs::create_dir_all(&dst).unwrap();
        let ctx = Context::new(dir.path());
        (dir, ctx, dst)
    }

    #[test]
    fn entry_apply_single_file() {
        let (dir, ctx, dst) = setup_ctx();
        File::create(dir.path().join("foo")).unwrap();
        let entry = Entry {
            names: IntoVec::Single("foo".to_string()),
            to: dst.to_string_lossy().to_string(),
            rename: None,
        };
        assert!(entry.apply(&ctx).is_ok());
        assert!(dst.join("foo").is_symlink());
    }

    #[test]
    fn entry_apply_multiple_files() {
        let (dir, ctx, dst) = setup_ctx();
        File::create(dir.path().join("a")).unwrap();
        File::create(dir.path().join("b")).unwrap();
        let entry = Entry {
            names: IntoVec::Multiple(vec!["a".to_string(), "b".to_string()]),
            to: dst.to_string_lossy().to_string(),
            rename: None,
        };
        assert!(entry.apply(&ctx).is_ok());
        assert!(dst.join("a").is_symlink());
        assert!(dst.join("b").is_symlink());
    }

    #[test]
    fn entry_apply_with_rename() {
        let (dir, ctx, dst) = setup_ctx();
        File::create(dir.path().join("rc.zsh")).unwrap();
        let entry = Entry {
            names: IntoVec::Single("rc.zsh".to_string()),
            to: dst.to_string_lossy().to_string(),
            rename: Some(IntoVec::Single(".zshrc".to_string())),
        };
        assert!(entry.apply(&ctx).is_ok());
        assert!(dst.join(".zshrc").is_symlink());
    }

    #[test]
    fn entry_apply_multiple_with_rename_vec() {
        let (dir, ctx, dst) = setup_ctx();
        File::create(dir.path().join("a")).unwrap();
        File::create(dir.path().join("b")).unwrap();
        let entry = Entry {
            names: IntoVec::Multiple(vec!["a".to_string(), "b".to_string()]),
            to: dst.to_string_lossy().to_string(),
            rename: Some(IntoVec::Multiple(vec![".a".to_string(), ".b".to_string()])),
        };
        assert!(entry.apply(&ctx).is_ok());
        assert!(dst.join(".a").is_symlink());
        assert!(dst.join(".b").is_symlink());
    }

    #[test]
    fn entry_apply_rename_length_mismatch() {
        let (dir, ctx, dst) = setup_ctx();
        File::create(dir.path().join("a")).unwrap();
        File::create(dir.path().join("b")).unwrap();
        let entry = Entry {
            names: IntoVec::Multiple(vec!["a".to_string(), "b".to_string()]),
            to: dst.to_string_lossy().to_string(),
            rename: Some(IntoVec::Single(".a".to_string())),
        };
        assert!(entry.apply(&ctx).is_err());
    }

    #[test]
    fn presets_deserialize_from_toml() {
        let toml_str = r#"
[presets]
default = [
  { names = ["zsh", "foot"], to = "~/.config" },
  { names = "tmux.conf", to = "~/", rename = [".tmux.conf"] },
]
"#;
        let presets: Presets = toml::from_str(toml_str).unwrap();
        assert!(presets.presets.contains_key("default"));
        let entries = &presets.presets["default"];
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn presets_deserialize_single_name_string() {
        let toml_str = r#"
[presets]
default = [
  { names = "tmux.conf", to = "~/", rename = ".tmux.conf" },
]
"#;
        let presets: Presets = toml::from_str(toml_str).unwrap();
        let entries = &presets.presets["default"];
        assert_eq!(entries.len(), 1);
        assert!(matches!(entries[0].names, IntoVec::Single(_)));
        assert!(matches!(entries[0].rename, Some(IntoVec::Single(_))));
    }
}
