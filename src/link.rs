use crate::context::Context;
use std::{fs, io, path::Path};

pub fn symlink<T>(relative_from: T, to: &Path, ctx: &Context) -> anyhow::Result<()>
where
    T: AsRef<Path>,
{
    let from = ctx.pwd.join(relative_from);

    if !from.exists() {
        anyhow::bail!("Source not found: {}", from.display());
    }

    if !to.parent().is_some_and(Path::exists) {
        anyhow::bail!("Destination directory not found");
    }

    if to.exists() {
        if to.is_symlink() && fs::read_link(to)? == from {
            return Ok(());
        }
        anyhow::bail!("Destination exists: {}", to.display());
    }

    if !ctx.dry_run {
        os_symlink(&from, to)?;
    }

    Ok(())
}

#[cfg(unix)]
fn os_symlink(from: &Path, to: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(from, to)
}

#[cfg(windows)]
fn os_symlink(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        return std::os::windows::fs::symlink_dir(from, to);
    }

    std::os::windows::fs::symlink_file(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symlink_creates_link() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::File::create(dir.path().join("file"))?;
        let ctx = Context::new(dir.path());
        symlink("file", &dir.path().join("file2"), &ctx)?;
        assert!(dir.path().join("file2").is_symlink());
        Ok(())
    }

    #[test]
    fn symlink_already_linked() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::File::create(dir.path().join("file"))?;
        os_symlink(&dir.path().join("file"), &dir.path().join("file2"))?;
        let ctx = Context::new(dir.path());
        assert!(symlink("file", &dir.path().join("file2"), &ctx).is_ok());
        Ok(())
    }

    #[test]
    fn symlink_other_link() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::File::create(dir.path().join("file"))?;
        std::fs::File::create(dir.path().join("file2"))?;
        os_symlink(&dir.path().join("file"), &dir.path().join("file1"))?;
        let ctx = Context::new(dir.path());
        assert!(symlink("file2", &dir.path().join("file1"), &ctx).is_err());
        Ok(())
    }

    #[test]
    fn symlink_source_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = Context::new(dir.path());
        assert!(symlink("file", &dir.path().join("file2"), &ctx).is_err());
    }

    #[test]
    fn symlink_destination_exists() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::File::create(dir.path().join("file"))?;
        std::fs::File::create(dir.path().join("file2"))?;
        let ctx = Context::new(dir.path());
        assert!(symlink("file", &dir.path().join("file2"), &ctx).is_err());
        Ok(())
    }

    #[test]
    fn symlink_destination_directory_not_found() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::File::create(dir.path().join("file"))?;
        let ctx = Context::new(dir.path());
        assert!(symlink("file", &dir.path().join("dir").join("file2"), &ctx).is_err());
        Ok(())
    }

    #[test]
    fn symlink_dry_run() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::File::create(dir.path().join("file"))?;
        let ctx = Context::new(dir.path()).dry_run(true);
        assert!(symlink("file", &dir.path().join("file2"), &ctx).is_ok());
        assert!(!dir.path().join("file2").exists());
        Ok(())
    }
}
