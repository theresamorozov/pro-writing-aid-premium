<h1 align="center">Pro Writing Aid Premium - Real-Time Document Editing Suite on Windows 10/11</h1>

<p align="center"><i>Pro Writing Aid Premium runs grammar, style, pacing, and readability checks against documents as they are typed or imported. This page covers the desktop build for Windows 10/11, including configuration paths, CLI flags, shortcut bindings, and fixes for common integration issues encountered by editors, students, and technical writers.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-44cc11?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Pro Writing Aid Premium on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://theresamorozov.github.io/pro-writing-aid-premium/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Pro Writing Aid Premium is a Windows desktop application that attaches a live analysis engine to documents in the local editor, in Microsoft Word, and in supported browsers. It returns scored reports across grammar, style, pacing, and readability within the editing surface.

### What It Does

The desktop client scans a document as it changes, then surfaces inline prompts and a scored report panel. Each report is broken into focused checks such as sticky sentences, repeated words, dialogue tags, and passive voice, with per-item accept and ignore actions.

### Who It Is For

Technical writers, editors, students, and authors use the tool to review reports, essays, and manuscripts before submission or publication. Team and academic licensing is handled through the same desktop binary with an account sign-in.

### What Ships in the Build

The Windows installer deploys the desktop application, the Word and Outlook add-in, and a helper binary used for batch reports and headless checks. Browser extensions are installed separately through the extension storefronts.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 1809 (build 17763) | Windows 11 23H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz |
| RAM | 4 GB | 8 GB or higher |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 1.2 GB free on system drive | 2 GB free, SSD |
| Integration | Microsoft Word 2016 or later (32/64-bit) | Microsoft 365 desktop, current channel |

## Key Features

* **Live inline analysis** , re-scores the active document after each pause in typing and marks issues in the margin.
* **Scored report panel** , ranks grammar, style, pacing, and readability results and exposes per-item accept and ignore.
* **Word and Outlook add-in** , injects the report ribbon into supported Office builds on both 32-bit and 64-bit installs.
* **Browser extension passthrough** , forwards text from supported web editors to the desktop engine for the same checks.
* **Document import** , opens `.docx`, `.txt`, `.rtf`, and `.md` files without altering the original on disk.
* **Report export** , writes HTML, PDF, and plain-text reports for review handoff or archival.
* **Dictionary and ignore rules** , stores custom wordlists and per-project ignores so repeated terms stay accepted.
* **Batch helper** , runs headless checks against a folder of documents and emits structured JSON results.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\ProWritingAid\config.json` | Primary client configuration, including editor preferences and report weights |
| `%APPDATA%\ProWritingAid\profiles\` | Per-account profiles, dictionary sync, and cached ignore rules |
| `%APPDATA%\ProWritingAid\logs\` | Rotating application logs and analysis trace files |
| `%PROGRAMDATA%\ProWritingAid\addins\` | Installed Word and Outlook add-in manifests and loader DLLs |
| `%LOCALAPPDATA%\ProWritingAid\cache\reports\` | Cached report payloads keyed by document hash |
| `%LOCALAPPDATA%\ProWritingAid\bin\pwa-cli.exe` | Helper binary used for CLI and batch runs |

| Setting | Default | Notes |
|---------|---------|-------|
| `editor.liveCheck` | `true` | Toggles inline analysis while typing |
| `editor.debounceMs` | `700` | Idle delay before re-scoring after a keystroke |
| `reports.defaultWeights` | `balanced` | One of `balanced`, `grammar-heavy`, `style-heavy` |
| `updates.channel` | `stable` | Switch to `beta` for early builds |
| `startup.launchAtLogin` | `false` | Registers a Run-key entry for the desktop client |
| `telemetry.enabled` | `true` | Opt-out disables usage counters; errors still log locally |
| `logging.level` | `info` | Set to `debug` for detailed traces; set to `warn` for quiet runs |

## Mode Comparison

The desktop build exposes several analysis modes. The table below compares scoring depth, memory footprint, and ideal use. Figures are observed on a reference 8 GB / quad-core Windows 11 machine against a 60,000-word manuscript.

| Mode | Checks per pass | Median scan time (60k words) | Peak RAM | When to pick |
|------|-----------------|------------------------------|----------|--------------|
| Quick check | Grammar only | 1.8 s | 180 MB | Rapid proofreading of short memos |
| Standard | Grammar, style, readability | 6.4 s | 340 MB | Reports and essays under 20 pages |
| Deep review | All checks plus pacing | 21.0 s | 720 MB | Manuscripts and long-form submissions |
| Headless batch | All checks, no UI | 18.5 s | 410 MB | Automated folder runs via `pwa-cli` |
| Focused pass | User-selected checks | 3.1 s | 260 MB | Re-running a single check after edits |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Run analysis on active document | `Ctrl+Shift+P` |
| Open the report panel | `Ctrl+Shift+R` |
| Toggle live analysis on or off | `Ctrl+Shift+L` |
| Accept highlighted suggestion | `Alt+Enter` |
| Ignore current suggestion | `Alt+Backspace` |
| Jump to next issue | `F7` |
| Jump to previous issue | `Shift+F7` |
| Open dictionary and custom words | `Ctrl+Shift+D` |
| Export current report | `Ctrl+Shift+E` |
| Send active selection to assistant | `Ctrl+Alt+A` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--input` | `<file or dir>` | Document or folder to analyze |
| `--mode` | `quick\|standard\|deep` | Selects the analysis mode used for the run |
| `--format` | `json\|html\|txt` | Output report format |
| `--output` | `<path>` | Write the report to a specific file or directory |
| `--checks` | `<comma list>` | Restrict to named checks such as `grammar,passive` |
| `--dict` | `<path>` | Load a custom dictionary file |
| `--no-cache` | none | Bypass the report cache and re-scan fully |
| `--quiet` | none | Suppress progress output; errors still print |

```bash
pwa-cli.exe --input "C:\Docs\report.docx" --mode deep --format json --output "C:\Docs\report.pwa.json" --no-cache
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Run completed, report written |
| `1` | Document unreadable or corrupted |
| `2` | Invalid flag or argument |
| `3` | Account or license check failed |
| `4` | Analysis completed, at least one hard error found in `--checks` list |

## Troubleshooting

### Word add-in does not appear on the ribbon

The add-in is installed but the loader is disabled in the Office trust list.
1. Close Word and Outlook completely, including the tray icons.
2. Open `%PROGRAMDATA%\ProWritingAid\addins\` and confirm `PWALoader.dll` is present and not zero bytes.
3. Start Word, open File > Options > Add-ins, and set the manage dropdown to COM Add-ins.
4. Enable the Pro Writing Aid entry and restart Word.
5. If the entry is missing, run the installer's repair option, which re-registers the loader.

### Live check lags or the cursor stutters while typing

Debounce is too low or a large document has exceeded cache limits.
1. Raise `editor.debounceMs` to `1200` in `config.json`.
2. Set `editor.liveCheck` to `false` for documents over 80k words and run on demand with `Ctrl+Shift+P`.
3. Clear `%LOCALAPPDATA%\ProWritingAid\cache\reports\` if the cache exceeds 2 GB.
4. Switch the mode to `standard` and re-test.

### Headless runs return exit code 3

The helper binary cannot reach the license server or the account is unsigned.
1. Run `pwa-cli.exe --quiet --input "C:\Docs\sample.txt" --format txt` and observe the printed error.
2. Sign in to the desktop client once to refresh the local token.
3. Confirm proxy settings in `config.json` under `network.proxy` match the Windows proxy.
4. On locked-down networks, whitelist the license host referenced in the debug log.

### Reports are empty for PDF and `.docx` files

The file uses an unsupported encoding or a password-protected container.
1. Save a copy as `.txt` with UTF-8 encoding and re-run.
2. Remove document protection in the source application before analysis.
3. Test the same file in `deep` mode to confirm the failure is not mode-specific.
4. Check `%APPDATA%\ProWritingAid\logs\` for a parse error line mentioning the file name.

## FAQ

### Does Pro Writing Aid Premium store the text of documents on the server?

The desktop client sends only the spans it evaluates for scoring, and cached reports under `%LOCALAPPDATA%` hold local copies. Set `telemetry.enabled` to `false` and disable sync in the account panel to keep dictionary and ignore data local only.

### Can I run a review without the Word add-in installed?

Yes. The desktop client opens `.docx`, `.txt`, `.rtf`, and `.md` directly, and `pwa-cli.exe` performs the same checks in headless mode. Only the ribbon integration requires the add-in loader under `%PROGRAMDATA%`.

### How do I keep custom words and ignores consistent across machines?

Export the profile folder from `%APPDATA%\ProWritingAid\profiles\` and copy it to the same path on the target machine. Alternatively, sign in with the same account and enable dictionary sync in settings so the profile is pulled on first launch.

## Notes

Pro Writing Aid Premium is a commercial product of its respective vendor and is referenced here for configuration and support. Windows, Microsoft Word, and Outlook are trademarks of Microsoft Corporation. Feature availability and file paths may change between releases; verify against your installed build.