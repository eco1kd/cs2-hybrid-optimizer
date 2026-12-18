<div align="center">

# CS2 Hybrid Optimizer

### High-Performance Native Counter-Strike 2 Optimizer

[![Release](https://img.shields.io/github/v/release/eco1kd/cs2-hybrid-optimizer?style=for-the-badge&logo=github&logoColor=white&color=181717)](https://github.com/eco1kd/cs2-hybrid-optimizer/releases)
![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Edition-dea584?style=for-the-badge&logo=rust&logoColor=white)
[![License](https://img.shields.io/badge/License-MIT-2ea44f?style=for-the-badge&logo=opensourceinitiative&logoColor=white)](https://github.com/eco1kd/cs2-hybrid-optimizer/blob/main/LICENSE)
![CS2](https://img.shields.io/badge/Counter--Strike%202-Optimizer-f0a04b?style=for-the-badge&logo=steam&logoColor=white)

### Stable Frametime - P-Core Scheduling - Safe Revert - Standalone ~1 MB Binary

| Select Language |
|:---:|
| **English** (current) &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; [**Russian**](./README_RU.md) |

</div>

---

## Overview

**CS2 Optimizer** is a native, lightweight, standalone Windows utility written in **Rust** that prepares Windows and Counter-Strike 2 for a stable session.

It deliberately applies only a **small set of changes with a real, measurable effect** and can undo every one of them. Tweaks that are placebo or can hurt (Nagle/TCP registry keys, standby-list purging, shader-cache wiping, Defender exclusions, kernel RAM locking, scheduler registry hacks) were removed in v2.4.0.

- **Single ~1 MB executable**, no runtimes or external DLLs
- **Instant startup**
- **Full revert** to the pre-optimizer state

> [!NOTE]
> Results depend on your hardware. The biggest gains are expected on hybrid Intel CPUs (P/E cores) and on systems where the power plan or Game DVR was limiting performance. Measure 1% / 0.1% lows with your own tool (for example CapFrameX or PresentMon) before and after.

---

## Architecture

| Component | Role | Technologies |
| --- | --- | --- |
| Core Engine | Native Windows execution | `Rust 2021`, `windows-sys`, `winreg` |
| Snapshot & Restore Engine | Automatic pre-optimizer snapshot and 1-click reversal | JSON snapshot (`optimizer_backup.json`), `serde` |
| Timer Layer | ~0.5ms timer resolution held for the whole game session | `NtSetTimerResolution`, process power-throttling opt-out |
| Game Integration | Steam library discovery, safe `autoexec.cfg` merge, P-Core affinity, High priority | Steam VDF parser, `steam.exe -applaunch 730`, Win32 Toolhelp32, `SetProcessAffinityMask` |

---

## Features

### What the optimizer does
- **High-Precision System Timer**: Requests ~0.5ms timer resolution and opts out of Windows 11 timer throttling. The timer is **held until `cs2.exe` exits**, then released (also on Ctrl+C or window close).
- **P-Core Affinity for Hybrid CPUs**: Detects Performance cores natively and pins `cs2.exe` to them, so the game is not scheduled on E-cores. No change on non-hybrid CPUs.
- **High Process Priority**: A watcher raises `cs2.exe` to `HIGH_PRIORITY_CLASS` after launch.
- **Power Plan**: Switches to the High Performance scheme (original plan is restored on revert).
- **GameDVR / Game Bar**: Disables background recording hooks.
- **Fullscreen Optimizations**: Disables hybrid fullscreen DWM optimizations for `cs2.exe`.
- **Safe `autoexec.cfg`**: Injects an isolated block (`fps_max 0`, `fps_max_ui 120`, `engine_low_latency_sleep_after_client_tick true`, `vprof_off`, `rate 1000000`). Your binds, crosshair, sensitivity and audio settings are preserved; a backup is made first.
- **Launch Options**: `-high -nojoy +fps_max 0 +exec autoexec`. Your fullscreen/windowed choice is not overridden.
- **100% Native Code**: Process enumeration and termination use the Win32 API directly.

### Snapshot & Restore (Undo / Revert)
- **Automatic System Snapshot**: On first run, captures the power plan, GameDVR and Fullscreen Optimizations state and backs up `autoexec.cfg`, saved to `optimizer_backup.json`.
- **1-Click Revert**: Option 2 in the menu or the `--revert` flag restores everything.
- **Backward compatible**: Snapshots created by v2.3.x also revert the old TCP / MMCSS / `Win32PrioritySeparation` / `DisablePagingExecutive` changes if you applied them earlier.

### Removed in v2.4.0 (and why)
| Removed | Reason |
| --- | --- |
| TCP `TcpAckFrequency` / `TCPNoDelay` | CS2 uses UDP; these keys only affect TCP. |
| MMCSS `SystemResponsiveness` / `NetworkThrottlingIndex` | No proven benefit, can hurt background responsiveness. |
| `Win32PrioritySeparation = 0x26` | No evidence of benefit for CS2. |
| `DisablePagingExecutive` | No gain, extra risk on low-RAM systems. |
| RAM Standby List purge | Windows manages it; purging forces re-reads from disk. |
| GPU / Steam shader cache wiping | Causes recompilation stutter after every run. |
| Windows Defender exclusion | Security downside, negligible FPS gain. |
| DNS flush, `-threads`, `-fullscreen` launch options | No effect or overrides user choice. |
| `--clean-only` mode | Only contained the removed cleanups. |
| `mm_dedicated_search_maxping`, voice and `r_show_build_info` cvars | Personal preferences, not performance. |

---

## How To Build

### Requirements
* [Rust](https://rustup.rs/) (cargo & rustc)

### One-Click Build (Windows)
Double-click `build.bat` or run:
```cmd
cargo build --release
```
The resulting binary will be located at:
```text
target/release/cs2-optimizer.exe
```

---

## How To Use

1. Download `cs2-optimizer.exe` from [Releases](../../releases).
2. Right-click and choose **Run as Administrator**.
3. Choose your language (English / Russian).
4. Choose **1** (optimize) or **2** (revert), then press `Y` or `Enter` to launch Counter-Strike 2.
5. Keep the console window open during your match: the ~0.5ms timer is held until the game exits.

---

## Safety

This project:
- Does NOT inject code into the CS2 game process
- Does NOT hook VAC modules or modify game memory
- Does NOT modify game binaries
- 100% compliant with Valve Anti-Cheat (VAC)

---

## License

MIT License
