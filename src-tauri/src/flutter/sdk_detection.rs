use std::path::{Path, PathBuf};

/// Returns the Flutter SDK root. Read-only: the installation is never touched.
pub fn detect(configured: Option<&Path>) -> Option<PathBuf> {
    let bin = if cfg!(windows) { "flutter.bat" } else { "flutter" };
    let has_flutter = |root: &Path| root.join("bin").join(bin).is_file();
    if let Some(root) = configured {
        return has_flutter(root).then(|| root.to_path_buf());
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .filter(|d| d.ends_with("bin"))
        .filter_map(|d| d.parent().map(Path::to_path_buf))
        .find(|root| has_flutter(root))
}
