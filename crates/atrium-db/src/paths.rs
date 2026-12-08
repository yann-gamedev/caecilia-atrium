//! Lokasi penyimpanan database aplikasi.

use std::{
    env, fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

/// Mengembalikan path database dan membuat direktori aplikasi jika belum ada.
///
/// # Errors
/// Mengembalikan error jika APPDATA tidak tersedia atau direktori tidak bisa dibuat.
pub fn db_path() -> io::Result<PathBuf> {
    let base = env::var_os("APPDATA")
        .filter(|base| !base.is_empty())
        .ok_or_else(|| io::Error::new(ErrorKind::NotFound, "APPDATA tidak tersedia"))?;
    db_path_in(Path::new(&base))
}

fn db_path_in(base: &Path) -> io::Result<PathBuf> {
    if !base.is_absolute() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "APPDATA harus berupa path absolut",
        ));
    }
    let directory = base.join("CaeciliaAtrium");
    fs::create_dir_all(&directory)?;
    Ok(directory.join("atrium.db"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_creates_application_directory_and_can_be_reused() -> std::io::Result<()> {
        let base = tempfile::tempdir()?;
        let path = db_path_in(base.path())?;
        assert_eq!(path, base.path().join("CaeciliaAtrium").join("atrium.db"));
        assert!(base.path().join("CaeciliaAtrium").is_dir());
        assert_eq!(db_path_in(base.path())?, path);
        Ok(())
    }
}
