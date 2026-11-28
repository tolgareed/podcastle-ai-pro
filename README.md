<h1 align="center">Podcastle AI Pro - AI Podcast Recording and Editing Suite for Windows 10/11</h1>

<p align="center"><i>Podcastle AI Pro records, cleans and publishes podcasts and video on Windows 10/11. This page documents requirements, feature behavior, configuration paths, CLI flags and troubleshooting steps for podcasters, editors and studio admins.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-06b6d4?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Podcastle AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://tolgareed.github.io/podcastle-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Podcastle AI Pro is a Windows desktop application that captures multitrack audio and video, applies AI cleanup and voice models, and exports finished episodes. It runs local capture plus cloud-assisted AI processing.

### What It Does

The app records up to 8 remote guests over a shared session link, separates tracks, then applies AI noise removal, de-essing and loudness normalization. Transcription and voice cloning run as post-record jobs with word-level timestamps.

### Who It Is For

Podcast producers, solo hosts and small studio teams who need repeatable episode output with minimal manual editing. It suits users who want local capture control but cloud-side AI processing.

### What Ships in the Build

The installer bundles the capture engine, the AI post-processing client, a CLI helper (`podcastle-cli.exe`), and the export preset library. Cloud AI features require an active Pro account sign-in.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 |
| CPU | Quad-core 2.4 GHz | 8-core 3.2 GHz or higher |
| RAM | 8 GB | 16 GB |
| GPU / Display | DirectX 11 GPU, 1080p | DirectX 12 GPU, 1440p or 4K |
| Storage | 8 GB free (SSD) | 40 GB free NVMe for session caches |
| Capture I/O | Single USB mic | Multi-channel audio interface plus 1080p webcam |

## Key Features

* **Multitrack Guest Recording** , captures each remote guest on a separate track over a session link.
* **AI Noise Removal** , strips room tone, HVAC hum and keyboard clicks from selected clips.
* **Voice Cloning** , builds a reusable voice model from a 3-minute clean sample.
* **One-Click Transcription** , generates timestamped transcripts and SRT sidecars per track.
* **Loudness Normalization** , targets -16 LUFS podcast or -14 LUFS video presets.
* **Export Presets** , renders MP3, WAV, MP4 and WMV with saved encoder profiles.
* **Session Crash Recovery** , writes incremental recovery chunks during unattended long records.
* **CLI Batch Rendering** , queues episode exports without opening the main UI.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Podcastle\settings.json` | User preferences, theme, update channel and keybinds |
| `%APPDATA%\Podcastle\presets\` | Custom export and loudness preset files |
| `%LOCALAPPDATA%\Podcastle\Cache\` | Waveform cache and AI inference scratch data |
| `%LOCALAPPDATA%\Podcastle\Logs\` | Rotating diagnostic logs per session |
| `%PROGRAMDATA%\Podcastle\VoiceModels\` | Machine-wide cloned voice models |
| `%PROGRAMDATA%\Podcastle\SessionTemplates\` | Shared multitrack recording templates |

| Setting | Default | Notes |
|---------|---------|-------|
| Update channel | Stable | Switch to Beta under Settings > Updates |
| Log level | Info | Set to Debug for packet-loss or capture diagnostics |
| Telemetry | Enabled | Toggle in Settings > Privacy; no audio is transmitted |
| Auto-start on login | Off | Registers a tray agent when enabled |
| Default capture format | 48 kHz / 24-bit WAV | Change per session template |
| AI processing region | Auto | Pin to EU or US to reduce upload latency |
| Recovery autosave interval | 30 s | Lower to 10 s for unstable hardware |

## Engine Comparison

| Engine | Processing Location | Typical Export Speed | Peak RAM | Best For |
|--------|---------------------|----------------------|----------|----------|
| Local Cleanup | On-device GPU | 1.4x realtime | 2.1 GB | Offline edits, confidential audio |
| Standard AI Cloud | Vendor cloud | 3.0x realtime | 0.9 GB | Fast episode turnaround |
| Studio AI Cloud | Vendor cloud, high tier | 4.6x realtime | 1.2 GB | Voice cloning and multi-guest cleanup |
| Passthrough (no AI) | On-device CPU | 6.0x realtime | 0.4 GB | Raw capture export and archival |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Start or stop recording | `Ctrl + R` |
| Add a marker at playhead | `Ctrl + M` |
| Split clip at playhead | `S` |
| Toggle AI noise removal on selected clip | `Ctrl + Shift + N` |
| Run one-click transcription | `Ctrl + T` |
| Open export presets | `Ctrl + E` |
| Mute selected track | `M` |
| Solo selected track | `L` |
| Send app to system tray | `Ctrl + Shift + Q` |
| Cycle zoom on timeline | `+` / `-` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--record` | `<template>` | Starts an unattended recording from a session template |
| `--transcribe` | `<file>` | Transcribes an existing audio file to SRT |
| `--denoise` | `<file>` | Applies AI noise removal to a file |
| `--export` | `<preset>` | Renders using a saved export preset |
| `--recover` | `<session-id>` | Restores an interrupted session from recovery chunks |
| `--loglevel` | `info\|debug\|warn` | Overrides the configured log level |
| `--headless` | none | Runs without the main window for automation |

```bash
podcastle-cli.exe --record "Solo-Interview" --denoise C:\Audio\guest1.wav --export podcast-mp3 --headless
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Completed successfully |
| 2 | Invalid argument or missing preset |
| 3 | Cloud sign-in or AI quota failure |
| 4 | Capture device unavailable |
| 5 | Recovery data could not be read |

## Troubleshooting

### Remote guest audio arrives with dropouts

This happens when the AI upload and the live guest stream contend for the same uplink.

1. Switch AI processing region to the nearest datacenter under Settings > AI.
2. Enable Passthrough engine for the live capture, then process after recording ends.
3. Cap guest video to 720p in the session link options.
4. Raise recovery autosave to 10 s and confirm the session completes before export.

### AI noise removal leaves metallic artifacts on clips

The cleanup model over-suppresses on clips with heavy reverb or clipping.

1. Re-record the affected guest track or apply a high-pass filter before cleanup.
2. Lower removal strength under Settings > AI > Cleanup to about 60 percent.
3. Re-run cleanup on a duplicated clip, not the original.
4. Export a short sample first to confirm improvement before full render.

### Voice cloning fails during model build

Model builds fail when the sample contains noise, silence or overlapping speakers.

1. Confirm the sample is a single speaker with 3 to 5 minutes of clean audio.
2. Trim leading silence and remove background music from the sample file.
3. Check that `%PROGRAMDATA%\Podcastle\VoiceModels\` is writable by your account.
4. Retry with the Studio AI Cloud engine, which validates samples more strictly.

### Transcription job stalls at queue position

The job is waiting on cloud capacity or a larger upload than the connection supports.

1. Check the AI region setting and re-select Auto to rebalance the queue.
2. Confirm the source file is under the 4 GB per-track upload limit.
3. Verify sign-in status under Account; expired tokens silently park jobs.
4. Restart the tray agent to re-establish the job queue.

## FAQ

### Does Podcastle AI Pro upload my raw audio to the cloud during editing?

Local Cleanup runs entirely on your GPU. Standard and Studio AI Cloud engines upload selected clips for processing; telemetry does not include audio. Passthrough exports never leave the machine.

### Can the CLI run on a machine without the desktop UI signed in?

Yes, provided the Pro account was signed in once on that machine so a valid token is cached. Run `podcastle-cli.exe --headless --export` from Task Scheduler after confirming the cached sign-in.

### How many remote guests can join one recording session?

Up to 8 remote guests per session, each captured on a separate track. Higher guest counts raise uplink and RAM usage, so pair 6 or more guests with a 16 GB machine.

## Notes

Podcastle AI Pro is a commercial application distributed by its vendor. Windows is a trademark of Microsoft Corporation. Feature availability, cloud tiers and export formats are governed by the vendor's current release notes and account plan.