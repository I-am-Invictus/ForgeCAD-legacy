# ADR-0005 — E2E Framework: Playwright on Node 20 (chromium headless shell), geckodriver fallback

- **Status:** Accepted
- **Date:** 2026-12-07
- **Deciders:** Phase 1 session

## Context

Phase 1 requires browser verification of acceptance criteria AC-1.1…AC-1.5
and performance baselines (AC-1.7). `TESTING.md` planned Playwright, but
the development machine ships **Node v18.19.1**, which current Playwright
rejects (requires Node 20+). The Phase 0 handoff documented a working
fallback: geckodriver 0.37.1 + Firefox 161 tarball + Xvfb (WebGL only
initializes under an X display on this host).

Phase 1 had to resolve this without disrupting existing tooling.

## Measurements (development machine, 2026-12-07)

| Check | Result |
|---|---|
| `nodejs.org` reachable; Node v20.18.1 linux-arm64 tarball downloads OK | yes |
| Node 20.18.1 + npm 10.8.2 installed to `~/.local/node20` (system Node 18 untouched) | OK |
| `npm install playwright` under Node 20 | OK |
| `npx playwright install chromium --only-shell` (chromium headless shell 1255 + ffmpeg) | OK |
| WebGL in playwright chromium headless shell (SwiftShader) | **works** (`WEBGL: WebKit WebGL` renderer string) |
| geckodriver 0.37.1 + Firefox 161.0.1 (`/tmp/opencode/gecko`, `/tmp/opencode/firefox`) + Xvfb | still available as fallback |

## Decision

1. **E2E framework: Playwright** (`@playwright/test`), driving the
   **chromium headless shell** installed by `npx playwright install
   chromium --only-shell`. WebGL rendering works via SwiftShader; FPS
   measurements are therefore software-rendering measurements and are
   labeled as such (budget comparisons in PERFORMANCE.md cite the backend).
2. **Node 20.18.1 is installed at `~/.local/node20`** as a standalone
   tarball. It is **not** the system default: system Node remains v18.19.1
   for anything that depends on it. All web tooling (npm install, vite,
   playwright) runs with `~/.local/node20/bin` first on PATH; this is
   recorded in `docs/development/DEVELOPMENT_SETUP.md`.
3. **Fallback (documented, not adopted):** geckodriver + Firefox 161 +
   Xvfb per the Phase 0 handoff recipe (§2.5). Use it if Playwright
   chromium regresses on this host; the artifacts live in `/tmp/opencode`
   and must be re-downloaded if wiped (URLs in the Phase 0 handoff).
4. E2E tests live in `web/e2e/` and run against the **production build**
   served by `vite preview` (honest startup/FPS numbers), via
   `web/playwright.config.ts`.

## Consequences

- Positive: a real, maintained E2E framework with tracing/retries; the
  planned Phase 2+ sketch-UI E2E tests land on the same stack; no system
  toolchain disruption.
- Negative: SwiftShader FPS is not representative of GPU hardware —
  absolute FPS values are baselines only; relative regressions on the same
  backend remain meaningful. Node version is now directory-dependent for
  web tasks (PATH discipline required; recorded in DEVELOPMENT_SETUP).
- `~/.local/node20` is machine-local state, not repository state; a fresh
  machine reproduces it with the documented install steps.

## Alternatives Considered

- **Stay on Node 18 + geckodriver only:** rejected — Playwright is the
  planned framework (TESTING.md), gives first-class assertions/tracing,
  and the Node 20 install is non-disruptive; WebDriver scripting is
  brittle for multi-step UI verification.
- **Upgrade system Node to 20:** rejected — unnecessary disruption; the
  tarball side-install achieves the same with zero risk to existing
  tooling.
- **Playwright full chromium (headed-capable) build:** not needed;
  `--only-shell` is smaller and sufficient for headless verification.