use regex::Regex;
use std::sync::LazyLock;

use super::SubtitleSearchResult;

static BD_RELEASE_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^|[\[\(\s._\-/+])(?:bd(?:(?:-?rip)|remux|mv|(?:-?box)|\d{3,4}p)?|blu-?ray)(?:$|[\]\)\s._\-/+])",
    )
    .ok()
});

/// Returns true when the release title indicates a Blu-ray / BD / BDRip source.
pub fn is_bd_release(title: &str) -> bool {
    BD_RELEASE_RE.as_ref().is_some_and(|re| re.is_match(title))
}

fn is_special_file(title: &str) -> bool {
    let lower = title.to_lowercase();
    lower.contains("sp")
        || lower.contains("ova")
        || lower.contains("special")
        || lower.contains("extra")
}

/// Filters subtitles for the target episode/special and stably prioritizes BD/BDRip releases first.
pub fn filter_and_sort_subtitles(
    files: Vec<SubtitleSearchResult>,
    target_ep: Option<&str>,
    is_special: bool,
) -> Vec<SubtitleSearchResult> {
    let mut selected = select_matching_subtitles(files, target_ep, is_special);
    selected.sort_by_key(|sub| !is_bd_release(&sub.title));
    selected
}

fn select_matching_subtitles(
    files: Vec<SubtitleSearchResult>,
    target_ep: Option<&str>,
    is_special: bool,
) -> Vec<SubtitleSearchResult> {
    if files.len() <= 1 {
        return files;
    }

    if let Some(ep) = target_ep {
        let ep_padded = if ep.len() == 1 {
            format!("0{}", ep)
        } else {
            ep.to_string()
        };

        let filtered: Vec<SubtitleSearchResult> = files
            .iter()
            .filter(|r| {
                r.title.contains(ep)
                    || r.title.contains(&ep_padded)
                    || r.title.contains(&format!("E{}", ep_padded))
                    || r.title.contains(&format!("e{}", ep_padded))
                    || is_special_file(&r.title)
            })
            .cloned()
            .collect();

        if !filtered.is_empty() {
            return filtered;
        }
    }

    if is_special {
        let specials: Vec<SubtitleSearchResult> = files
            .iter()
            .filter(|r| is_special_file(&r.title))
            .cloned()
            .collect();
        if !specials.is_empty() {
            return specials;
        }
    }

    files
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_sub(provider: &str, title: &str) -> SubtitleSearchResult {
        SubtitleSearchResult {
            provider: provider.to_string(),
            title: title.to_string(),
            episode: None,
            language: "JP".to_string(),
            download_url: format!("https://example.com/{}", title),
            file_format: "ass".to_string(),
        }
    }

    #[test]
    fn test_is_bd_release_matches_expected_tags_and_avoids_false_positives() {
        assert!(is_bd_release(
            "K-ON! - [FLsnow][K-ON!][07][BDRIP][AVC_AAC][720p].sub.7z"
        ));
        assert!(is_bd_release(
            "K-ON! - [Tsundere] K-On! - 07 [BDRip h264 1920x1080 FLAC][63A292FD].ja.srt"
        ));
        assert!(is_bd_release(
            "K-ON! - [anime4life.] K-ON! 07 (BD1080p AC3 10bit) [x265 HEVC].srt"
        ));
        assert!(is_bd_release("Show - 01 [BD].ass"));
        assert!(is_bd_release("Show - 01 [BD-Rip].srt"));
        assert!(is_bd_release("Show - 01 [Blu-Ray].ass"));
        assert!(is_bd_release("Show - 01 [BluRay 1080p].srt"));
        assert!(is_bd_release("Show - 01 [BDRemux].ass"));

        assert!(!is_bd_release(
            "K-ON! - [CoalGuys] K-ON!! S2 - 07 [F58A5866].en+jp.ass"
        ));
        assert!(!is_bd_release(
            "K-ON! - [DMHY&IFS][HDRip][K_On][07][AVC_AAC].jp.ass"
        ));
        assert!(!is_bd_release(
            "K-ON! - けいおん!.S01E07.WEBRip.Netflix.ja[cc].srt"
        ));
        assert!(!is_bd_release("Show - 01 [ABCD1234].ass"));
        assert!(!is_bd_release("Show - 01 [BD123456].ass"));
        assert!(!is_bd_release("Abduction - 01.ass"));
    }

    #[test]
    fn test_filter_and_sort_prioritizes_bd_stably_over_existing_order() {
        let files = vec![
            mock_sub("Jimaku.cc", "K-ON! - [CoalGuys] 07.ass"),
            mock_sub("Jimaku.cc", "K-ON! - [DMHY&IFS][HDRip][07].ass"),
            mock_sub("Jimaku.cc", "K-ON! - [FLsnow][07][BDRIP].sub.7z"),
            mock_sub("Jimaku.cc", "K-ON! - [Tsundere] 07 [BDRip 1080p].srt"),
            mock_sub("Jimaku.cc", "K-ON! - [anime4life.] 07 (BD1080p).srt"),
            mock_sub("Jimaku.cc", "K-ON! - WEBRip.07.srt"),
            mock_sub("Kitsunekko", "K-ON! - [anime4life.] Complete (BD1080p).srt"),
            mock_sub("Kitsunekko", "K-ON! - [SGS] [BDRip Vol. 1 Extra].sub.zip"),
        ];

        let sorted = filter_and_sort_subtitles(files, Some("07"), false);
        let titles: Vec<&str> = sorted.iter().map(|s| s.title.as_str()).collect();

        assert_eq!(
            titles,
            vec![
                "K-ON! - [FLsnow][07][BDRIP].sub.7z",
                "K-ON! - [Tsundere] 07 [BDRip 1080p].srt",
                "K-ON! - [anime4life.] 07 (BD1080p).srt",
                "K-ON! - [SGS] [BDRip Vol. 1 Extra].sub.zip",
                "K-ON! - [CoalGuys] 07.ass",
                "K-ON! - [DMHY&IFS][HDRip][07].ass",
                "K-ON! - WEBRip.07.srt",
            ]
        );
    }
}
