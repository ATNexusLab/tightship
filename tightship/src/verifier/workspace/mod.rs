//! Prepares a private repository copy and temporary shell home.

mod snapshot;

use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub(super) struct Workspace {
    directory: tempfile::TempDir,
    pub(super) root: PathBuf,
    pub(super) copy: PathBuf,
    pub(super) shell_home: PathBuf,
}

impl Workspace {
    pub(super) fn prepare(cwd: &Path, permissions: &toml::Table) -> io::Result<Self> {
        let mut builder = tempfile::Builder::new();
        builder.prefix("tightship-verifier-");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(fs::Permissions::from_mode(0o700));
        }
        let directory = builder.tempdir()?;
        let root = directory.path().canonicalize()?;
        let copy = root.join("copy");
        snapshot::create(cwd, &copy)?;
        let shell_home = root.join("shell-home");
        fs::create_dir(&shell_home)?;
        fs::write(
            shell_home.join("config.toml"),
            toml::to_string(permissions).map_err(io::Error::other)?,
        )?;
        Ok(Self {
            directory,
            root,
            copy,
            shell_home,
        })
    }

    pub(super) fn close(self) -> io::Result<()> {
        self.directory.close()
    }
}
