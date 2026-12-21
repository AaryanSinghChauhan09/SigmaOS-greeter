# SigmaOS-greeter — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-greeter` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Slick login greeter with user list & a11y
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-greeter` · Version `0.1.0` · Kind `greeter` · Category `Desktop/UI`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** 6 unit tests passing with cargo test --offline
- **Next Milestone:** PAM integration and greetd IPC daemon connection
- **Primary Language & Build:** `Rust` (`Cargo.toml`, `Makefile`)
- **Codebase Footprint:** 7 source file(s), 859 non-empty LOC, 2 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `anyhow`, `env_logger`, `log`, `serde`, `thiserror`, `toml`
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-greeter.git` · Last Commit: `07667b0 (2026-12-07) Greeter session CLI: user registry, selection, auth state machine, a11y flags, TOML persistence` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** None declared
- **Consolidation / Suite Status:** Consolidated into suite `desktop` (`SigmaOS-desktop-environment`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present (WARNING: contains unreplaced `$comp` placeholder)
- **Reverse Dependents (0):** None
- **Declared Dependencies (1, 0 unresolved):**
- `SigmaOS-system` -> Resolved to sibling `SigmaOS-system` (Maturity: `Implemented`, LOC: 535)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Desktop, Wayland Compositor, UI, Audio & Accessibility)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** Hyprland & Sway / wlroots (Wayland compositor & IPC); PipeWire & WirePlumber (low-latency audio/video graph); Waybar, GTK4 & Orca/AT-SPI2 (modular shell & accessibility).

- Keep compositor/UI event loops non-blocking; offload heavy I/O or IPC work to background workers.
- Respect XDG Base Directory specs, Wayland protocols, and portal sandboxing instead of hardcoded home paths.
- Ensure first-class keyboard navigation, high-contrast theming, and AT-SPI2 accessibility labels across UI surfaces.
- For audio/media paths, avoid locks and heap allocations on real-time callback threads.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Replace `$comp` template placeholders in `wiki/` and sync to the SigmaOS GitHub Wiki.
- [ ] Deliver declared next milestone: PAM integration and greetd IPC daemon connection.

### 4.2 Architecture & Feature Roadmap (Desktop, Wayland Compositor, UI, Audio & Accessibility)

1. Achieve full Wayland protocol / XDG Desktop Portal compliance with non-blocking IPC and hot-reloadable configuration (Hyprland/Waybar pattern).
2. Ensure complete keyboard-first navigation, high-contrast themes, and AT-SPI2 screen-reader coverage.
3. Add headless Wayland/PipeWire integration tests for window/audio routing and latency bounds.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** PAM integration and greetd IPC daemon connection
- **Test evidence:** 6 unit tests passing with cargo test --offline
- Declared next milestone: PAM integration and greetd IPC daemon connection
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
