# FilePilot

**FilePilot — open-source desktop filesystem analysis and planning toolkit.**

**Working codename.** The public product name has not been decided (governance
condition C2). Do not treat "FilePilot" as a cleared trademark.

> **Pre-alpha, no release.** No binaries are distributed. The production
> executor is **blocked**. The only integrated product surface is
> **read-only**. Portuguese version: [README.pt-BR.md](README.pt-BR.md).

## What it does today (verified)

| Area | State | Evidence |
|---|---|---|
| Read-only scanning: no symlink following, depth/entry/error limits, cancellation | Working | `crates/fp-core/src/scanner.rs` + tests |
| Search by name/extension/size/date/kind, sorting, grouping | Working | `crates/fp-core/src/query.rs` |
| Storage inventory (hardlinks counted once), large-file listing | Working | `fp-core::query::inventory` |
| Conservative duplicate detection (size → content hash), **never deletes** | Working | `crates/fp-core/src/duplicates.rs` |
| Planner: destination conflicts, cycles, NFC/case collisions, topological order | Working (pure) | `crates/fp-core/src/planner.rs` |
| Plan preview (Markdown) + extra-space estimate | Working | `crates/fp-core/src/report.rs` |
| Read-only IPC workspace with opaque root IDs and relative paths | Working | `apps/desktop/src-tauri/src/workspace.rs` |
| Async scan with progress, isolated cancellation, typed IPC errors | Working | `start_scan`/`scan_status`/`cancel_scan` |
| Tauri v2 + Svelte 5 desktop shell | Working on Linux | `apps/desktop/` |
| Journal, claims, recovery, experimental executor | Laboratory only | `crates/fp-journal/`, `tools/fp-poc-rs/` |

## What does not work or is blocked

- **Production executor:** blocked until critical invariants are demonstrated.
- **Any write over IPC:** there is no command to move, copy, rename, delete or
  create a directory in the product.
- **Delete:** does not exist in the domain by design.
- **Undo in the UI, automation, cross-filesystem moves, installer, packaging.**
- **Windows and macOS:** not tested. Descriptor-anchored operations return
  `UnsupportedPlatform` outside Linux.

## Security in one sentence

The frontend is untrusted: no absolute path crosses IPC, roots are opened by
the operator in the backend and exposed as opaque IDs, and the final component
is resolved with `openat2`/`O_NOFOLLOW` from the root descriptor. This reduces
symlink and root-escape classes; it **does not eliminate** TOCTOU between
validation and the final syscall. Read [docs/SECURITY.md](docs/SECURITY.md)
before trusting this code with anything.

## Platforms

- **Linux:** the only validated platform (CachyOS, kernel 7.3.7, KDE Wayland
  session, WebKitGTK). The real desktop flow was exercised through
  `tauri-driver` + `WebKitWebDriver`.
- **Other platforms:** not supported, not validated.

## Build and test

Requires Rust 1.100+ (edition 2024) and Node 22+.

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo audit

npm --prefix apps/desktop install
npm --prefix apps/desktop run build
npx --prefix apps/desktop tsc --noEmit
npm --prefix apps/desktop run test:a11y
```

Tauri v2 Linux system dependencies (Debian/Ubuntu example):

```bash
sudo apt install build-essential curl wget file libssl-dev libxdo-dev \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
```

Full instructions: [BUILDING.md](BUILDING.md).

## Running the read-only workspace

The operator authorizes roots at process start; the frontend never receives
those paths:

```bash
FP_WORKSPACE_ROOTS="$HOME/Documents:$HOME/Downloads" cargo run -p fp-desktop
cargo run -p fp-desktop -- --root "$HOME/Documents"
```

The "Workspace real" panel lists roots by opaque ID and short name, scans,
searches, groups duplicates and generates plan previews. Nothing is moved or
deleted.

## Verified numbers

- **192 Rust tests**, **35 Python scenarios**, **14 Playwright tests** passing
  (see the current run in `docs/governance/fp-gov-003b/`).
- Rust line coverage: measured with `llvm-cov` (see
  `docs/governance/fp-gov-003b/`).
- Benchmarks use **synthetic fixtures only**. tmpfs and local physical
  filesystem numbers are reported separately and must not be read as SSD/HDD
  performance.
- The real Tauri/WebKitGTK flow was exercised end to end; automated tests are
  not human accessibility evaluation.

## Repository layout

| Path | Role |
|---|---|
| `crates/fp-domain` | Domain types: identity, scoped paths, plan, rules, states |
| `crates/fp-fs` | Descriptor-anchored filesystem operations |
| `crates/fp-sys` | Linux syscalls (the only `unsafe` boundary) |
| `crates/fp-journal` | SQLite journal, WAL, claims, recovery |
| `crates/fp-core` | Scanner, pure planner, queries, duplicates, preview |
| `tools/fp-poc-rs` | Experimental harness and benchmarks |
| `apps/desktop` | Tauri v2 + Svelte 5 + TypeScript |
| `docs/governance` | Governance operations and evidence |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md). Contributions that enable destructive
operations without demonstrated invariants are rejected.

## Security

Do not open a public issue with an exploit. See [SECURITY.md](SECURITY.md).

## License

Apache-2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE),
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)). Final license confirmation is
governance condition C3 and belongs to the owner.
