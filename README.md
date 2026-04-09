# kern-installer-src

Windows **portable bootstrapper** (`kern-portable.exe`): installs a project-local **`.kern/`** by downloading release assets, verifying SHA256, and delegating to **`.kern/bin/kern.exe`**.

## Releases (this repository)

GitHub **Releases** on **`entrenchedosx/kern-installer-src`** publish:

| Asset | Role |
|--------|------|
| `kern-portable.exe` | This bootstrapper (built here in CI). |
| `kern-core.exe` | Full Kern compiler (copied from the matching tag on [`entrenchedosx/kern`](https://github.com/entrenchedosx/kern)). |
| `kern-runtime.zip` | `kern-registry` tree for the portable runtime layout. |
| `kargo-<tag>.tar.gz` | Kargo CLI bundle. |
| `kern-SHA256SUMS` | Checksums for `kern-core.exe`, `kern-runtime.zip`, `kern-portable.exe`. |
| `kargo-SHA256SUMS` | Checksums for the Kargo tarball. |

`kern-portable init` defaults to **`KERN_PORTABLE_REPO=entrenchedosx/kern-installer-src`**. Until this repo has a published GitHub Release, the bootstrapper **automatically falls back** to **`entrenchedosx/kern`** for the same release tag (so `init` still works).

## Tagging workflow

1. Create a matching **`vX.Y.Z`** release on **[entrenchedosx/kern](https://github.com/entrenchedosx/kern)** with the compiler/runtime/kargo payloads first (CI there publishes the files this workflow pulls).
2. Push tag **`vX.Y.Z`** to **this** repository.  
   **`.github/workflows/release.yml`** builds `kern-portable.exe`, downloads the same-tag assets from `entrenchedosx/kern`, writes a fresh **`kern-SHA256SUMS`** for the portable trio, and uploads everything to the release on **kern-installer-src**.

## Build locally

From this repository’s root (the `Cargo.toml` with `[workspace]`):

```powershell
cargo build --release
# target\release\kern-portable.exe
```

On Windows, **`kern-portable.exe` requests elevation** (`requireAdministrator`): you get a **UAC prompt** on each launch. That grants **symlink creation** for unpacking the Kargo `tar.gz` (otherwise you can see **os error 1314** on unprivileged accounts). Library tests live in `kern-portable-bootstrap`; the CLI crate sets `test = false` on the binary so `cargo test` is not blocked by the admin manifest.

Optional: align **`kern-portable-bootstrap/KERN_VERSION.txt`** with the main Kern release.

### “Venv” activation (PATH)

After `init`, `.kern/Scripts/` contains **PowerShell** and **cmd** activators (same idea as Python’s `venv`):

- **PowerShell** (from project root): `. .\.kern\Scripts\Activate.ps1` — then `kern` and `kargo.cmd` work on `PATH`. Run `kern-deactivate` to restore.
- **cmd.exe**: `.kern\Scripts\activate.bat` — use `.kern\Scripts\deactivate-kern.cmd` to restore.

## Environment

| Variable | Meaning |
|----------|---------|
| `KERN_PORTABLE_REPO` | Override GitHub `owner/repo` (default: `entrenchedosx/kern-installer-src`). |
| `KERN_PORTABLE_RELEASE` | Release spec: `latest`, `v1.2.3`, `nightly`, … |
| `GITHUB_TOKEN` | Optional; helps with API rate limits. |
| `KERN_ROOT_CACHE` | Optional fast path to an existing `.kern` root. |

## License

GPL-3.0 — see [LICENSE](LICENSE).
