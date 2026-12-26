<p align="center">
  <img src="docs/assets/kayriva-banner.svg" width="1120" alt="Kayriva — Your model, running locally. Your own workspace. Chat, notebooks, project files and tools." />
</p>

# Kayriva

**A native Rust local-first AI workspace for conversations, notebooks, coding, and study.**

Bring local models, optional remote GPU servers, structured notebooks, and project files together in a single fast desktop application. All local inference, chats, notebooks, and usage history stay on your computer.

**v2.0.0-beta.1 · Rust Native (`iced`) · Linux · Windows · English · Türkçe**

<p>
  <a href="#get-started"><img src="docs/assets/nav-start.svg" width="260" alt="Get started — Setup and your first chat" /></a>
  <a href="#find-your-model"><img src="docs/assets/nav-models.svg" width="260" alt="Choose a model — Find a fit for your hardware" /></a>
  <a href="#work-with-your-projects"><img src="docs/assets/nav-projects.svg" width="260" alt="Work with projects — Files, research and tools" /></a>
</p>

## Your workspace, at a glance

<img src="docs/assets/kayriva-desktop.png" width="1120" alt="Kayriva v2.0.0-beta.1 frameless native Rust desktop interface in English with custom titlebar, embedded Kayriva emblem, smooth Noto Sans typography, Notebooks above Projects, and the clean chat composer." />

*Actual `v2.0.0-beta.1` frameless native Rust desktop capture in English using an isolated clean workspace (fixture notebooks, project, and chats; no personal data or credentials).*

## What you can do

| Workspace area | Highlights |
| --- | --- |
| **Conversations & Workflows** | Stream replies with reasoning logs, pin important messages, fork chats, export to Markdown or self-contained printable HTML, open the offline `Ctrl+K` Command Palette, save prompt templates, and attach context inline with `@file` or `@not`. Built-in slash modes include `/goal`, `/plan`, `/grill-me`, `/boost`, `/compact`, `/teamwork`, `/learn`, `/browser`, `/swarm`, and `/compare` (A/B timing and tok/s table). |
| **Notebooks & Auto-Sectioned Studio** | Create dedicated notebooks above your projects with preset templates and an optional starter note. Chats inside a notebook are grounded in its sources, and substantive replies are automatically structured into selectable, expandable section cards in the right-hand Studio—with `#tag` filtering and one-click Quiz, Flashcards, or Mind Map generation per section or across multiple selections. |
| **Interactive Study Tools** | Generate single-card Quizzes (countdown timer, hints, animated feedback, retry-missed), flip Flashcards backed by SQLite SM-2 spaced repetition, Checklists, and Mind Maps. Import and export Anki `.tsv` decks, export printable study sheets (`.md`), read PDFs with the embedded pure-Rust extractor (plus optional `pdftotext` / bounded OCR fallback), and stay focused with the built-in Pomodoro timer. |
| **Files, Git & Isolated Worktrees** | Browse, create, preview, and edit project files in the side pane. Inspect diffs, create disk-backed workspace checkpoints with one-click rollback, isolate parallel edits in Git worktrees, and export unified `.patch` files for safe review. |
| **Remote GPU & Parallel Pool** | Keep heavy inference off your laptop by connecting one or more remote GPU endpoints via `kayriva-remote-agent` (or the included Colab notebook). Configure session keys strictly in RAM, scan and load remote models, and distribute `/swarm` or `/compare` workloads round-robin across multiple servers. |
| **MCP Integrations & Trust Verification** | Discover local `SKILL.md` skills and MCP configurations, browse verified entries, check SHA-256 integrity, and filter strictly to trusted extensions. Run local coding tools asynchronously with explicit approval modes. |

## Find your model

**692 verified variants · 122 model families · 18 brands**

Browse verified Hugging Face metadata (repository, revision, file size, SHA-256 checksum, and license) grouped by model family or flat variants. Filter by brand, task, size, or installed state, and use **GPU + RAM** placement with live hardware telemetry to pick a comfortable fit for your system.

Model weights and runtime binaries are downloaded separately from the application. Performance depends on your selected quantization, runtime, and hardware.

## Get started

### Download prebuilt packages (`v2.0.0-beta.1`)

| Platform | File | Type |
| --- | --- | --- |
| **Linux (universal)** | `Kayriva-2.0.0-beta.1-x86_64.AppImage` | Portable Type 2 AppImage (16.88 MiB, no install) |
| **Debian / Ubuntu** | `kayriva_2.0.0~beta.1_amd64.deb` | Installer package with desktop entry & icon (12.41 MiB) |
| **Fedora / RHEL / openSUSE** | `kayriva-2.0.0~beta.1-1.x86_64.rpm` | RPM package with desktop entry & icon (13.29 MiB) |
| **Windows (installer)** | `Kayriva-2.0.0-beta.1-x64-Setup.exe` | NSIS Setup installer, EN/TR, shortcuts & uninstaller (16.84 MiB) |
| **Windows (portable)** | `Kayriva-2.0.0-beta.1-x86_64-portable.exe` | Single-file zero-install executable (52.50 MiB) |

Verify downloads with `SHA256SUMS.txt`. Standalone builds embed model, extension, and skill catalogs plus the remote Colab notebook and store user data in `%LOCALAPPDATA%\Kayriva` (Windows) or `$XDG_DATA_HOME/kayriva` (Linux).

### Build from source (Rust)

Requirements: Rust toolchain (stable) and system graphics libraries for `iced` / `wgpu`.

```bash
git clone https://github.com/sayrias/Kayriva.git
cd Kayriva/kayriva-rs
cargo build --release --workspace
./target/release/kayriva-desktop
```

### Launch the prebuilt local launcher

If binaries are placed under `bin/kayriva` and `bin/kayriva-remote-agent`:

```bash
./kayriva
```

### Connect a Remote GPU server (optional)

Open `colab/Kayriva_Remote_GPU_Server.ipynb` or run `kayriva-remote-agent` on a remote host. Paste the generated connection card in **Settings → General → Remote GPU → Add server**. Session API keys stay strictly in RAM and are never written to settings files.

The hardened remote agent enforces:
- Constant-time Bearer token verification with random per-session key generation when `KAYRIVA_AGENT_API_KEY` is unset.
- Strict HTTPS host allowlisting (`huggingface.co`, `hf.co`, `github.com`, `githubusercontent.com`) for model downloads.
- Loopback-only (`127.0.0.1` / `localhost` / `[::1]`) upstream proxying.
- Bounded parallel downloads (max 4 concurrent jobs, 1–16 streams) and background readiness polling before reporting `ready`.

## Local by design

Your conversations, notebooks, templates, checkpoints, and usage statistics are stored locally in SQLite and Markdown. **Local inference stays on your machine with zero application telemetry.** External requests happen only when you enable downloads, web search, remote GPU connections, MCP servers, or update checks.

*Local MCP extensions execute with your operating-system user permissions and are not sandboxed.*

<p>
  <img src="docs/assets/local-workflow.svg" width="1120" alt="Project files pass through Kayriva to a local model. Web and MCP tools participate in the workflows you enable." />
</p>

[Linux requirements](docs/linux-distribution.md) · [Model guide](docs/models.md) · [Remote GPU guide](docs/remote-colab.md) · [Tools and integrations](docs/integrations.md) · [Rust migration notes](docs/rust-migration-plan.md) · [Release notes (v2.0.0-beta.1)](docs/releases/v2.0.0-beta.1.en.md)

*Some detailed guides are currently available in Turkish.*

Source-code license: Apache-2.0 for the Rust workspace (`kayriva-rs/`). Models, fonts, and third-party components retain their respective licenses.
