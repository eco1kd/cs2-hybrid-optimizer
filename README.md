<div align="center">

# CS2 Hybrid Optimizer

### High-Performance Native Counter-Strike 2 Optimizer

[![Release](https://img.shields.io/github/v/release/eco1kd/cs2-hybrid-optimizer?style=for-the-badge&logo=github&logoColor=white&color=181717)](https://github.com/eco1kd/cs2-hybrid-optimizer/releases)
![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Edition-dea584?style=for-the-badge&logo=rust&logoColor=white)
[![License](https://img.shields.io/badge/License-MIT-2ea44f?style=for-the-badge&logo=opensourceinitiative&logoColor=white)](https://github.com/eco1kd/cs2-hybrid-optimizer/blob/main/LICENSE)
![CS2](https://img.shields.io/badge/Counter--Strike%202-Optimizer-f0a04b?style=for-the-badge&logo=steam&logoColor=white)

### Eliminate Stutters - Stabilize FPS - Crisp Sub-Tick Hitreg - Standalone ~1 MB Binary

| Select Language |
|:---:|
| **English** (current) &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; [**Russian**](./README_RU.md) |

</div>

---

## Overview

**CS2 Optimizer** is a native, lightweight, standalone Windows utility written in **Rust** designed to eliminate frame-time spikes, optimize system latency, and prepare Windows for **Counter-Strike 2**.

Rewritten from the ground up in Rust, it delivers maximum performance without requiring Python runtimes, external DLLs, or slow unpackers:
- **Single ~1 MB executable**
- **Instant startup (~5ms)**
- **Zero antivirus false-positives**
- **Direct Windows NT kernel syscalls**

The primary goal is to improve:
- 0.1% and 1% Low FPS consistency
- Input and network latency (Sub-Tick hit registration)
- Shader compilation stutter prevention
- RAM Standby List freeing without paging to disk

---

## Architecture

| Component | Role | Technologies |
| --- | --- | --- |
| Core Engine | Memory-safe, zero-allocation native Windows execution | `Rust 2021`, `windows-sys`, `winreg`, `ntdll`, `kernel32` |
| Snapshot & Restore Engine | Automatic pre-optimizer snapshot and full 1-click reversal | JSON state snapshot (`optimizer_backup.json`), `serde`, direct registry/power restoration |
| NT Kernel Layer | Standby List purge, High-Precision ~0.5ms timer lock, RAM kernel locking | Native NT API (`NtSetSystemInformation`, `NtSetTimerResolution`, `DisablePagingExecutive`) |
| Network Layer | Nagle's algorithm disable (`TcpAckFrequency = 1`, `TCPNoDelay = 1`) & MMCSS profile uncapping | Windows Registry (`Tcpip\Parameters\Interfaces`, `SystemProfile`) |
| Game Integration | Steam library discovery, Safe Sub-Tick autoexec, P-Core Affinity | Steam VDF parser, `steam.exe -applaunch 730`, Win32 Toolhelp32, `SetProcessAffinityMask` |

---

## Features

### Snapshot & Restore (Undo / Revert)
- **Automatic System Snapshot**: On first run, captures exact pre-optimizer registry states, power plan GUID, and creates a backup of `autoexec.cfg` in `optimizer_backup.json`.
- **1-Click Revert**: Option 2 in the menu or running with `--revert` restores all original Windows settings and restores previous autoexec configurations.
- **Clean-Only Mode**: Option 3 in the menu or running with `--clean-only` purges caches and Standby List without touching the registry.

### Cache & Memory
- **GPU Cache Reset**: Purges D3DSCache, NVIDIA DXCache/GLCache/ComputeCache, AMD DxCache/DxcCache/OglCache/VkCache, and Intel ShaderCache.
- **Steam Shader Cache Cleanup**: Cleans AppID 730 shader data in `steamapps/shadercache/730`.
- **RAM Standby List Purge**: Calls NT API with `SeProfileSingleProcessPrivilege` to flush standby memory pages without purging working sets of active background apps.
- **Safe NT Kernel RAM Lock**: Applies `DisablePagingExecutive = 1` only on systems with **$\ge$ 16 GB of physical RAM** (verified natively via `GlobalMemoryStatusEx`). Automatically skipped on lower memory systems to prevent Non-Paged Pool exhaustion and BSODs.
- **High-Precision System Timer**: Requests and locks timer resolution to ~0.5ms with fail-safe `SetConsoleCtrlHandler` protection (restores timer even on Ctrl+C or window close).

### System & Network
- **TCP Latency Tuning**: Disables packet buffering (Nagle's algorithm) on all network adapters for instantaneous Sub-Tick hit registration.
- **MMCSS System Profile**: Sets `SystemResponsiveness = 0` and `NetworkThrottlingIndex = 0xffffffff`.
- **Win32PrioritySeparation**: Sets `0x26` for maximum foreground process responsiveness.
- **Power Plan**: Locks Windows into the High Performance power scheme.
- **Fullscreen Optimizations**: Disables hybrid fullscreen DWM optimizations for `cs2.exe`.
- **GameDVR**: Disables Xbox GameBar background recording hooks.
- **DNS Flush**: Clears DNS cache before connecting to matchmaking.
- **100% Native Code**: No `wmic` or `taskkill` subprocesses; process enumeration and termination are handled directly via Win32 API.

### CS2 Launch & Background Watcher
- **Multi-Drive Library Support**: Automatically detects CS2 across any SSD drive or library folder.
- **Safe Sub-Tick `autoexec.cfg`**: Injects an isolated optimizer block with `rate 1000000` while preserving your personal binds, crosshairs, and sensitivity intact.
- **P-Core Affinity for Hybrid CPUs**: Calculates Performance-Core affinity mask to prevent frame drops on Intel 12th-14th+ Gen hybrid processors.
- **Native Steam AppLaunch**: Starts CS2 via `steam.exe -applaunch 730` ensuring all parameters are passed.
- **Native Background Booster**: Thread monitors `cs2.exe`, elevates priority to `HIGH_PRIORITY_CLASS`, and locks P-Core affinity.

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
4. Review the optimization summary and press `Y` or `Enter` to launch Counter-Strike 2.
5. Keep the console window open during your match to maintain the ~0.5ms high-precision timer.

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
