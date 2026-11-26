use std::path::{Path, PathBuf};

pub struct Context {
    pub pwd: PathBuf,
    pub dry_run: bool,
}

impl Context {
    pub fn new<P: AsRef<Path>>(pwd: P) -> Self {
        Context {
            pwd: pwd.as_ref().to_path_buf(),
            dry_run: false,
        }
    }

    pub fn dry_run(self, flag: bool) -> Self {
        Self {
            dry_run: flag,
            ..self
        }
    }
}
