# MemoryKit

A Rust reimplementation of a Windows memory optimizer — one click, and **you can see exactly what happened**.

Feature-parity target: [Sordum Reduce Memory v1.8](https://www.sordum.org/9197/reduce-memory-v1-8/) (working-set trimming, `/F` list flush, threshold-based auto optimization, tray, autostart, i18n, legacy CLI switches).

> Independent implementation. No source code or icon assets from the original project are used, and the product name is different.

## Features

- **One-click reclaim** — trims process working sets via `EmptyWorkingSet` (≈0.3–1 s for ~200 processes).
- **Optional deep clean** — flush the Modified Page List and purge the Standby List (administrator required).
- **Safety rails** — `lsass`, `csrss`, `dwm`, `MsMpEng` and friends are never touched, not even configurable away.
- **Explainable reports** — every run yields `{scanned, optimized, excluded, failed, skipped_small, skipped_protected, failures[]}`; CLI supports `--json`.
- **Threshold auto optimization** — runs only when usage exceeds the threshold *and* the interval has elapsed (3–99999 s, clamped).
- **Zero network** — no requests, no telemetry; logs contain only process names and PIDs.
- **Single-file portable** — two executables, no runtime dependencies.

## Quick start

```powershell
.\memorykit-gui.exe                          # desktop app
.\memorykit.exe status
.\memorykit.exe optimize
.\memorykit.exe optimize --flush --json       # elevated
.\memorykit.exe config set threshold-percent 30
```

Legacy switches still work: `memorykit.exe /O`, `/F`, `/E chrome.exe`, `/?`.

## Build

```powershell
cargo build --release --workspace
# -> target\release\memorykit.exe, target\release\memorykit-gui.exe
```

```powershell
cargo fmt --all
cargo clippy -p memorykit-core -p memorykit-cli --all-targets -- -D warnings
cargo test -p memorykit-core -p memorykit-cli
```

The GUI crate targets Windows and is built by the `build-windows` CI job.

## Documentation

Primary documents are written in Chinese; see [docs/PRD.md](docs/PRD.md), [docs/架构设计.md](docs/架构设计.md) (architecture), [docs/CLI规范.md](docs/CLI规范.md) (CLI contract), [docs/用户手册.md](docs/用户手册.md) (user manual).

Run `pwsh -File scripts/preflight.ps1` for the local gate that needs no Rust toolchain.

## Compatibility

Windows 10 1809+ / Windows 11, x64.

## License

[MIT](LICENSE). Read [SECURITY.md](SECURITY.md) before distributing — antivirus false positives are expected for unsigned memory tools.
