use anyhow::Result;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::PathBuf;
use std::sync::LazyLock;

use super::{read_cached_json, SubtitleSearchResult, CACHE_TTL_30_DAYS};

static DIR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"href="/dirlist\.php\?dir=subtitles%2Fjapanese%2F([^/\"&]+)%2F""#)
        .expect("Valid regex syntax")
});

static HTML_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<[^>]*>").expect("Valid regex syntax"));

static FILE_LINK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"href="(subtitles/japanese/[^"]+)"[^>]*>(.*?)</a>"#).expect("Valid regex syntax")
});

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CachedKitsunekkoEntry {
    pub slug: String,
    pub name: String,
}

pub struct KitsunekkoProvider {
    client: reqwest::Client,
    cache_dir: PathBuf,
}

impl KitsunekkoProvider {
    pub fn new(client: reqwest::Client, cache_dir: PathBuf) -> Self {
        Self { client, cache_dir }
    }

    /// Load or update local Kitsunekko index cache (~/.cache/subsink/kitsunekko_index.json)
    pub async fn ensure_index(&self) -> Result<Vec<CachedKitsunekkoEntry>> {
        let cache_path = self.cache_dir.join("kitsunekko_index.json");

        if let Some(entries) =
            read_cached_json::<Vec<CachedKitsunekkoEntry>>(&cache_path, CACHE_TTL_30_DAYS)
        {
            if !entries.is_empty() {
                return Ok(entries);
            }
        }

        let entries = self.fetch_index().await?;
        if !entries.is_empty() {
            if let Ok(file) = File::create(&cache_path) {
                let _ = serde_json::to_writer(file, &entries);
            }
        }

        Ok(entries)
    }

    async fn fetch_index(&self) -> Result<Vec<CachedKitsunekkoEntry>> {
        let url = "https://kitsunekko.net/dirlist.php?dir=subtitles%2Fjapanese%2F";
        let resp = match self.client.get(url).send().await {
            Ok(r) => r,
            Err(_) => return Ok(Vec::new()),
        };

        if !resp.status().is_success() {
            return Ok(Vec::new());
        }

        let html = match resp.text().await {
            Ok(t) => t,
            Err(_) => return Ok(Vec::new()),
        };

        let mut entries = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for cap in DIR_RE.captures_iter(&html) {
            let raw_slug = &cap[1];
            if !seen.insert(raw_slug.to_string()) {
                continue;
            }

            let decoded_name = urlencoding::decode(raw_slug)
                .unwrap_or_else(|_| raw_slug.into())
                .replace('+', " ");

            entries.push(CachedKitsunekkoEntry {
                slug: raw_slug.to_string(),
                name: decoded_name,
            });
        }

        Ok(entries)
    }

    /// Fetch files for a selected anime folder slug with 30 days local cache
    pub async fn fetch_files(
        &self,
        slug: &str,
        anime_name: &str,
    ) -> Result<Vec<SubtitleSearchResult>> {
        let safe_slug = slug.replace(['/', '+'], "_");
        let cache_path = self
            .cache_dir
            .join(format!("kitsunekko_{}_files.json", safe_slug));

        let cached_files: Option<Vec<SubtitleSearchResult>> =
            read_cached_json(&cache_path, CACHE_TTL_30_DAYS);

        if let Some(files) = cached_files.filter(|f| !f.is_empty()) {
            return Ok(files);
        }
        let fetched = self.scrape_folder_files(slug, anime_name).await?;
        if !fetched.is_empty() {
            if let Ok(file) = File::create(&cache_path) {
                let _ = serde_json::to_writer(file, &fetched);
            }
        }
        Ok(fetched)
    }

    fn parse_file_entry(rel_path: &str, raw_text: &str, anime_name: &str) -> SubtitleSearchResult {
        let clean_text = HTML_TAG_RE.replace_all(raw_text, "").trim().to_string();
        let decoded = html_escape::decode_html_entities(&clean_text).to_string();
        let file_name = if decoded.is_empty() {
            rel_path
                .split('/')
                .next_back()
                .unwrap_or(rel_path)
                .to_string()
        } else {
            decoded
        };
        let ext = ["ass", "srt", "zip", "7z", "rar"]
            .into_iter()
            .find(|e| file_name.ends_with(&format!(".{e}")))
            .unwrap_or("sub");
        let encoded_path = rel_path
            .split('/')
            .map(urlencoding::encode)
            .collect::<Vec<_>>()
            .join("/");
        SubtitleSearchResult {
            provider: "Kitsunekko".to_string(),
            title: format!("{anime_name} - {file_name}"),
            episode: None,
            language: "JP".to_string(),
            download_url: format!("https://kitsunekko.net/{encoded_path}"),
            file_format: ext.to_string(),
        }
    }

    async fn scrape_folder_files(
        &self,
        slug: &str,
        anime_name: &str,
    ) -> Result<Vec<SubtitleSearchResult>> {
        let folder_url = format!(
            "https://kitsunekko.net/dirlist.php?dir=subtitles%2Fjapanese%2F{}%2F",
            slug
        );
        let Ok(resp) = self.client.get(&folder_url).send().await else {
            return Ok(Vec::new());
        };
        let Ok(html) = resp.text().await else {
            return Ok(Vec::new());
        };
        let results = FILE_LINK_RE
            .captures_iter(&html)
            .map(|cap| Self::parse_file_entry(&cap[1], &cap[2], anime_name))
            .collect();
        Ok(results)
    }
}
