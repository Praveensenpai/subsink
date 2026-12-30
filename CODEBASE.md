# CODEBASE.md: subsink Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
Entrypoint ──> CLI/Parser ──> Domain Logic ──> Infra/IO
```

## 2. Global Constraints & Architecture Patterns
- **Primary Language**: Rust 2021 edition
- **Architectural Paradigm**: Role-based (domain/, infra/, api/cli/, tui/)
- **Hard Constraints**: <400 lines/file, <60 lines/fn, zero production unwrap(), 0 warnings.
- **Target Distribution**: Linux x86_64 standalone binary

## 3. Module & Interface Skeleton

### `src/main.rs` (Role: general, Lines: 301)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use anyhow :: { bail , Result } , use inquire :: { Select , Text } , use std :: env , use std :: path :: { Path , PathBuf } , use provider :: { SubtitleProvider , SubtitleSearchResult , UnifiedAnimeEntry } , use syncer :: SubtitleSyncer 

### `src/parser.rs` (Role: general, Lines: 301)
- **Responsibility**: Core general logic in src/parser.rs
- **Imports**: use regex :: Regex , use std :: path :: Path , use std :: sync :: LazyLock 
- **Types & Enums**:
  ```rust
  pub struct AnimeMetadata
  ```
- **Public Functions & Signatures**:
  ```rust
  fn parse_anime_filename (file_path : & Path) -> AnimeMetadata
  ```

### `src/provider/filter.rs` (Role: general, Lines: 159)
- **Responsibility**: Core general logic in src/provider/filter.rs
- **Imports**: use regex :: Regex , use std :: sync :: LazyLock , use super :: SubtitleSearchResult 
- **Public Functions & Signatures**:
  ```rust
  fn is_bd_release (title : & str) -> bool
  fn filter_and_sort_subtitles (files : Vec < SubtitleSearchResult > , target_ep : Option < & str > , is_special : bool ,) -> Vec < SubtitleSearchResult >
  ```

### `src/provider/jimaku.rs` (Role: general, Lines: 176)
- **Responsibility**: Core general logic in src/provider/jimaku.rs
- **Imports**: use anyhow :: Result , use regex :: Regex , use serde :: { Deserialize , Serialize } , use std :: fs :: File , use std :: path :: PathBuf , use std :: sync :: LazyLock , use super :: { read_cached_json , SubtitleSearchResult , CACHE_TTL_30_DAYS } 
- **Types & Enums**:
  ```rust
  pub struct CachedJimakuEntry
  pub struct JimakuProvider
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (client : reqwest :: Client , cache_dir : PathBuf) -> Self
  async fn ensure_index (& self) -> Result < Vec < CachedJimakuEntry > >
  async fn fetch_files (& self , id : u64 , anime_name : & str ,) -> Result < Vec < SubtitleSearchResult > >
  ```

### `src/provider/kitsunekko.rs` (Role: general, Lines: 176)
- **Responsibility**: Core general logic in src/provider/kitsunekko.rs
- **Imports**: use anyhow :: Result , use regex :: Regex , use serde :: { Deserialize , Serialize } , use std :: fs :: File , use std :: path :: PathBuf , use std :: sync :: LazyLock , use super :: { read_cached_json , SubtitleSearchResult , CACHE_TTL_30_DAYS } 
- **Types & Enums**:
  ```rust
  pub struct CachedKitsunekkoEntry
  pub struct KitsunekkoProvider
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (client : reqwest :: Client , cache_dir : PathBuf) -> Self
  async fn ensure_index (& self) -> Result < Vec < CachedKitsunekkoEntry > >
  async fn fetch_files (& self , slug : & str , anime_name : & str ,) -> Result < Vec < SubtitleSearchResult > >
  ```

### `src/provider.rs` (Role: general, Lines: 353)
- **Responsibility**: Core general logic in src/provider.rs
- **Imports**: use anyhow :: { anyhow , Result } , use serde :: { Deserialize , Serialize } , use std :: collections :: HashMap , use std :: fmt , use std :: fs :: File , use std :: io :: Write , use std :: path :: { Path , PathBuf } , use std :: time :: { Duration , SystemTime } , use zip :: ZipArchive 
- **Types & Enums**:
  ```rust
  pub struct SubtitleSearchResult
  pub struct UnifiedAnimeEntry
  pub struct SubtitleProvider
  ```
- **Public Functions & Signatures**:
  ```rust
  fn normalize_title (s : & str) -> String
  fn new () -> Self
  async fn ensure_cache (& self) -> Result < Vec < UnifiedAnimeEntry > >
  async fn fetch_entry_files (& self , entry : & UnifiedAnimeEntry , target_ep : Option < & str > , is_special : bool ,) -> Result < Vec < SubtitleSearchResult > >
  fn filter_subtitles (files : Vec < SubtitleSearchResult > , target_ep : Option < & str > , is_special : bool ,) -> Vec < SubtitleSearchResult >
  async fn download_subtitle (& self , result : & SubtitleSearchResult , dest_dir : & Path ,) -> Result < PathBuf >
  ```

### `src/scanner/subtitles.rs` (Role: general, Lines: 105)
- **Responsibility**: Core general logic in src/scanner/subtitles.rs
- **Imports**: use std :: collections :: { HashMap , HashSet } , use std :: path :: { Path , PathBuf } 
- **Public Functions & Signatures**:
  ```rust
  fn is_subtitle_extension (ext : & str) -> bool
  fn detect_videos_with_subtitles (videos : & [PathBuf]) -> Vec < bool >
  ```

### `src/scanner.rs` (Role: general, Lines: 353)
- **Responsibility**: Core general logic in src/scanner.rs
- **Imports**: pub use subtitles :: detect_videos_with_subtitles , use anyhow :: Result , use inquire :: { Select , Text } , use std :: cmp :: Ordering , use std :: collections :: HashSet , use std :: path :: { Path , PathBuf } , use walkdir :: WalkDir 
- **Public Functions & Signatures**:
  ```rust
  fn is_video_extension (ext : & str) -> bool
  fn is_video_file (path : & Path) -> bool
  fn scan_video_files (base_dir : & Path , max_depth : usize) -> Vec < PathBuf >
  fn format_video_display (path : & Path , videos_dir : & Path , cwd : & Path , cwd_is_home : bool ,) -> String
  fn discover_video_files (videos_dir : & Path , cwd : & Path , home_dir : Option < & Path > ,) -> Vec < PathBuf >
  fn sort_video_files (files : & mut [PathBuf] , cwd : & Path , cwd_is_home : bool)
  fn select_video_file () -> Result < PathBuf >
  fn natural_path_cmp (left : & Path , right : & Path) -> Ordering
  fn natural_cmp (left : & str , right : & str) -> Ordering
  ```

### `src/search.rs` (Role: general, Lines: 196)
- **Responsibility**: Core general logic in src/search.rs
- **Imports**: use anyhow :: Result , use fuzzy_matcher :: skim :: SkimMatcherV2 , use fuzzy_matcher :: FuzzyMatcher , use inquire :: Select , use crate :: provider :: UnifiedAnimeEntry 
- **Public Functions & Signatures**:
  ```rust
  fn score_entry (matcher : & SkimMatcherV2 , entry : & UnifiedAnimeEntry , query : & str) -> Option < i64 >
  fn fuzzy_filter_entries (entries : & [UnifiedAnimeEntry] , query : & str) -> Vec < UnifiedAnimeEntry >
  fn select_anime_entry (entries : Vec < UnifiedAnimeEntry > , default_query : & str ,) -> Result < Option < UnifiedAnimeEntry > >
  ```

### `src/syncer.rs` (Role: general, Lines: 329)
- **Responsibility**: Core general logic in src/syncer.rs
- **Imports**: use anyhow :: { anyhow , Context , Result } , use std :: path :: { Path , PathBuf } , use std :: process :: { Command , Stdio } 
- **Types & Enums**:
  ```rust
  pub enum SyncResult
  pub struct SubtitleSyncer
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new () -> Self
  fn sync_subtitle (& self , video_path : & Path , raw_sub_path : & Path , output_sub_path : & Path ,) -> Result < SyncResult >
  fn parse_alass_shift (output : & str) -> String
  fn evaluate_alass_output (output : & str) -> SyncResult
  fn parse_alass_offset_seconds (output : & str) -> Option < f64 >
  fn parse_offset_string (input : & str) -> Result < i64 >
  fn apply_manual_offset (input_path : & Path , output_path : & Path , offset_ms : i64) -> Result < () >
  fn shift_subtitle_text (content : & str , offset_ms : i64) -> String
  ```

### `src/tui/app.rs` (Role: tui, Lines: 362)
- **Responsibility**: Core tui logic in src/tui/app.rs
- **Imports**: use crossterm :: event :: { KeyCode , KeyEvent , KeyModifiers } , use fuzzy_matcher :: skim :: SkimMatcherV2 , use ratatui :: widgets :: ListState , use std :: path :: PathBuf , use crate :: provider :: { SubtitleSearchResult , UnifiedAnimeEntry } 
- **Types & Enums**:
  ```rust
  pub enum AppStep
  pub enum AppAction
  pub struct App
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (videos : Vec < PathBuf > , entries : Vec < UnifiedAnimeEntry >) -> Self
  fn filter_videos (& mut self)
  fn toggle_hide_subtitled (& mut self)
  fn filter_animes (& mut self)
  fn handle_key (& mut self , key : KeyEvent) -> Option < AppAction >
  ```

### `src/tui/dialogs.rs` (Role: tui, Lines: 108)
- **Responsibility**: Core tui logic in src/tui/dialogs.rs
- **Imports**: use ratatui :: { layout :: { Constraint , Direction , Layout , Rect } , style :: { Modifier , Style } , text :: { Line , Span } , widgets :: { Clear , Paragraph } , Frame , } , use super :: app :: App , use super :: theme :: * 
- **Public Functions & Signatures**:
  ```rust
  fn render_syncing (frame : & mut Frame < '_ > , area : Rect , app : & App)
  fn render_completed (frame : & mut Frame < '_ > , area : Rect , app : & App)
  fn centered_rect (percent_x : u16 , percent_y : u16 , r : Rect) -> Rect
  ```

### `src/tui/render.rs` (Role: tui, Lines: 118)
- **Responsibility**: Core tui logic in src/tui/render.rs
- **Imports**: use ratatui :: { layout :: { Constraint , Direction , Layout , Rect } , style :: { Modifier , Style } , text :: { Line , Span } , widgets :: { Block , Borders , Paragraph } , Frame , } , use super :: app :: { App , AppStep } , use super :: dialogs :: { render_completed , render_syncing } , use super :: theme :: * , use super :: views :: { render_search_anime , render_select_subtitle , render_select_video } 
- **Public Functions & Signatures**:
  ```rust
  fn render (frame : & mut Frame < '_ > , app : & mut App)
  ```

### `src/tui/theme.rs` (Role: tui, Lines: 48)
- **Responsibility**: Core tui logic in src/tui/theme.rs
- **Imports**: use ratatui :: style :: { Color , Modifier , Style } , use ratatui :: widgets :: { Block , BorderType , Borders } 
- **Public Functions & Signatures**:
  ```rust
  fn default_block (title : & str) -> Block < 'static >
  fn active_block (title : & str) -> Block < 'static >
  fn style_selected () -> Style
  fn style_normal () -> Style
  ```

### `src/tui/views/tests.rs` (Role: tui, Lines: 43)
- **Responsibility**: Core tui logic in src/tui/views/tests.rs
- **Imports**: use crossterm :: event :: { KeyCode , KeyEvent , KeyModifiers } , use ratatui :: { backend :: TestBackend , Terminal } , use super :: render_select_subtitle , use crate :: provider :: SubtitleSearchResult , use crate :: tui :: app :: { App , AppStep } 

### `src/tui/views.rs` (Role: tui, Lines: 384)
- **Responsibility**: Core tui logic in src/tui/views.rs
- **Imports**: use ratatui :: { layout :: { Constraint , Direction , Layout , Rect } , style :: { Color , Modifier , Style } , text :: { Line , Span } , widgets :: { List , ListItem , Paragraph , Wrap } , Frame , } , use super :: app :: App , use super :: theme :: * 
- **Public Functions & Signatures**:
  ```rust
  fn render_select_video (frame : & mut Frame < '_ > , area : Rect , app : & mut App)
  fn render_search_anime (frame : & mut Frame < '_ > , area : Rect , app : & mut App)
  fn render_select_subtitle (frame : & mut Frame < '_ > , area : Rect , app : & mut App)
  ```

### `src/tui.rs` (Role: tui, Lines: 207)
- **Responsibility**: Core tui logic in src/tui.rs
- **Imports**: use anyhow :: Result , use crossterm :: event :: { self , Event } , use crossterm :: execute , use crossterm :: terminal :: { disable_raw_mode , enable_raw_mode , EnterAlternateScreen , LeaveAlternateScreen , } , use ratatui :: backend :: CrosstermBackend , use ratatui :: Terminal , use std :: io :: stdout , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use std :: time :: Duration , use crate :: provider :: { SubtitleProvider , SubtitleSearchResult , UnifiedAnimeEntry } , use crate :: syncer :: SubtitleSyncer , use app :: { App , AppAction , AppStep } 
- **Types & Enums**:
  ```rust
  pub struct TerminalGuard
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new () -> Result < Self >
  async fn run_tui (videos : Vec < PathBuf > , entries : Vec < UnifiedAnimeEntry >) -> Result < () >
  ```

### `src/ui.rs` (Role: tui, Lines: 78)
- **Responsibility**: Core tui logic in src/ui.rs
- **Imports**: use console :: style , use indicatif :: { ProgressBar , ProgressStyle } , use inquire :: ui :: { Attributes , Color , RenderConfig , StyleSheet , Styled } , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn print_banner ()
  fn custom_render_config () -> RenderConfig < 'static >
  fn create_spinner (msg : & 'static str) -> ProgressBar
  fn print_step (step : usize , total : usize , title : & str)
  fn print_success (msg : & str)
  fn print_info (msg : & str)
  fn print_warning (msg : & str)
  ```

## 4. Execution Lifecycle Trace
1. **Startup**: Entrypoint parses CLI flags & dispatches command.
2. **Execution**: Core domain logic processes inputs and evaluates rules.
3. **Persistence / I/O**: Domain logic calls infra for disk/terminal I/O.
4. **Exit**: Graceful termination with standard exit codes.

## 5. Build, Test & Lint Gates (Not Runtime Verification)
```bash
cargo build --release --target x86_64-unknown-linux-gnu
cargo test --all-targets
cargo clippy --all-targets -- -D warnings && cargo fmt --check
# Gates only; verify changed behavior by running the app/binary/UI.
```
