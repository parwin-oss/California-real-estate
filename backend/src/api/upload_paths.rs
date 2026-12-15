use std::{
    fs,
    path::{Path as FilePath, PathBuf},
};

pub(crate) fn listing_media_directory(upload_root: &FilePath, listing_id: i64) -> Option<PathBuf> {
    let canonical_root = fs::canonicalize(upload_root).ok()?;
    let listings_path = canonical_root.join("listings");
    let listings_metadata = fs::symlink_metadata(&listings_path).ok()?;
    if listings_metadata.file_type().is_symlink() || !listings_metadata.is_dir() {
        return None;
    }
    let listings_directory = fs::canonicalize(&listings_path).ok()?;
    if !listings_directory.starts_with(&canonical_root) {
        return None;
    }

    let listing_path = listings_directory.join(listing_id.to_string());
    let listing_metadata = fs::symlink_metadata(&listing_path).ok()?;
    if listing_metadata.file_type().is_symlink() || !listing_metadata.is_dir() {
        return None;
    }
    let listing_directory = fs::canonicalize(listing_path).ok()?;
    if listing_directory.parent() != Some(listings_directory.as_path())
        || !listing_directory.starts_with(&canonical_root)
    {
        return None;
    }

    Some(listing_directory)
}

pub(crate) fn listing_media_file_path(
    upload_root: &FilePath,
    listing_id: i64,
    filename: &str,
) -> Option<PathBuf> {
    let path = FilePath::new(filename);
    if path.file_name()?.to_str()? != filename
        || filename.is_empty()
        || filename.chars().any(char::is_control)
    {
        return None;
    }
    Some(listing_media_directory(upload_root, listing_id)?.join(filename))
}

pub(crate) fn stored_listing_image_file_path(
    upload_root: &FilePath,
    listing_id: i64,
    stored_path: &str,
) -> Option<PathBuf> {
    let prefix = format!("/uploads/listings/{listing_id}/");
    let filename = stored_path.strip_prefix(&prefix)?;
    if !filename.ends_with(".webp")
        || filename.contains('/')
        || filename.contains('\\')
        || filename.chars().any(char::is_control)
    {
        return None;
    }
    listing_media_file_path(upload_root, listing_id, filename)
}

#[cfg(test)]
mod tests {
    use super::{listing_media_directory, listing_media_file_path};
    use std::{fs, path::PathBuf, time::SystemTime};

    fn temporary_root() -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "california-real-estate-uploads-{}-{timestamp}",
            std::process::id()
        ))
    }

    #[test]
    fn only_resolves_files_inside_the_listing_upload_directory() {
        let root = temporary_root();
        let listing = root.join("listings/12");
        fs::create_dir_all(&listing).expect("create listing media directory");

        assert_eq!(
            listing_media_file_path(&root, 12, "photo.webp"),
            Some(listing.join("photo.webp"))
        );
        assert!(listing_media_file_path(&root, 12, "../secret.webp").is_none());
        assert!(listing_media_file_path(&root, 12, "subdir/photo.webp").is_none());

        fs::remove_dir_all(&root).expect("remove temporary upload directory");
    }

    #[cfg(unix)]
    #[test]
    fn refuses_listing_directories_that_are_symlinks() {
        use std::os::unix::fs::symlink;

        let root = temporary_root();
        let listings = root.join("listings");
        let outside = root.join("outside");
        fs::create_dir_all(&listings).expect("create listings directory");
        fs::create_dir_all(&outside).expect("create outside directory");
        symlink(&outside, listings.join("12")).expect("create listing directory symlink");

        assert!(listing_media_directory(&root, 12).is_none());

        fs::remove_dir_all(&root).expect("remove temporary upload directory");
    }
}
