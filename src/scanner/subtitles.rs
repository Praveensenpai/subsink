use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const SUBTITLE_EXTENSIONS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub"];

pub fn is_subtitle_extension(ext: &str) -> bool {
    SUBTITLE_EXTENSIONS
        .iter()
        .any(|&e| e.eq_ignore_ascii_case(ext))
}

fn is_matching_sub_filename(candidate: &str, video_stem: &str, video_name: &str) -> bool {
    let Some((sub_stem, ext)) = candidate.rsplit_once('.') else {
        return false;
    };
    if !is_subtitle_extension(ext) {
        return false;
    }
    matches_prefix_boundary(sub_stem, video_stem)
        || (!video_name.is_empty() && matches_prefix_boundary(sub_stem, video_name))
}

fn matches_prefix_boundary(sub_stem: &str, base: &str) -> bool {
    sub_stem == base
        || sub_stem
            .strip_prefix(base)
            .is_some_and(|rest| rest.starts_with('.'))
}

fn collect_dir_filenames(dir: &Path) -> HashSet<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return HashSet::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let file_type = entry.file_type().ok()?;
            if !file_type.is_file() {
                return None;
            }
            entry.file_name().into_string().ok()
        })
        .collect()
}

/// Detects sidecar subtitle presence for each video while reading each parent directory once.
pub fn detect_videos_with_subtitles(videos: &[PathBuf]) -> Vec<bool> {
    let mut dir_cache: HashMap<PathBuf, HashSet<String>> = HashMap::new();
    videos
        .iter()
        .map(|video| {
            let Some(parent) = video.parent() else {
                return false;
            };
            let files = dir_cache
                .entry(parent.to_path_buf())
                .or_insert_with(|| collect_dir_filenames(parent));
            video_matches_dir_files(video, files)
        })
        .collect()
}

fn video_matches_dir_files(video_path: &Path, dir_files: &HashSet<String>) -> bool {
    let Some(video_stem) = video_path.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let video_name = video_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");

    dir_files
        .iter()
        .any(|name| is_matching_sub_filename(name, video_stem, video_name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::tempdir;

    #[test]
    fn test_matches_sidecar_subtitles_and_avoids_prefix_collisions() {
        let dir = tempdir().expect("create tempdir");
        let ep1 = dir.path().join("K-ON! - E01 [1080p].mkv");
        let ep7 = dir.path().join("K-ON! - E07 [Japanese] [1080p].mkv");
        let ep10 = dir.path().join("K-ON! - E010 [1080p].mkv");
        let ep1_short = dir.path().join("Show - E01.mkv");

        File::create(&ep1).expect("create ep1");
        File::create(&ep7).expect("create ep7");
        File::create(&ep10).expect("create ep10");
        File::create(&ep1_short).expect("create ep1_short");

        // Create sidecars for ep7 (.ja.srt) and ep10 (Show - E010.ja.srt)
        File::create(dir.path().join("K-ON! - E07 [Japanese] [1080p].ja.srt"))
            .expect("create ep7 sub");
        File::create(dir.path().join("Show - E010.ja.srt")).expect("create ep10 sub");
        File::create(dir.path().join("K-ON! - E01 [1080p].ass")).expect("create ep1 ass");

        let flags = detect_videos_with_subtitles(&[ep1, ep7, ep10, ep1_short]);
        assert_eq!(flags, vec![true, true, false, false]);
    }
}
