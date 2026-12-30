<div align="center">

# subsink

**Find Japanese anime subtitles and sync them automatically to your video files in one terminal flow.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/subsink/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/subsink/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/subsink?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/play-circle.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.gif" alt="subsink showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/search.svg?color=%2389b4fa" width="16" height="16" /> | **Dual Search** | Searches Jimaku.cc and Kitsunekko together across 7,200+ anime titles. |
| <img src="https://api.iconify.design/lucide/audio-waveform.svg?color=%23a6e3a1" width="16" height="16" /> | **Auto Timing Sync** | Aligns subtitle timestamps directly to your video's speech using ALASS. |
| <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23f9e2af" width="16" height="16" /> | **Smart Title Cleanup** | Reads release filenames automatically to match the right show and episode. |
| <img src="https://api.iconify.design/lucide/play.svg?color=%23cba6f7" width="16" height="16" /> | **Instant Preview** | Press `p` when finished to watch right away in `mpv`. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

Requires `ffmpeg` and `alass-cli`.

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/subsink/main/install.sh | bash
```

Update anytime:

```bash
subsink update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/subsink.git
cd subsink && cargo build --release
install -Dm 755 target/release/subsink ~/.local/bin/subsink
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
subsink        # Launch the interactive picker
subsink --cli  # Use simple step-by-step prompts
```

Pick a video, choose a subtitle release, and `subsink` saves the synced subtitle right next to your video.

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
