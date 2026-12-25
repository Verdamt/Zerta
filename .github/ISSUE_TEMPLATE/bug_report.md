---
name: Bug report
about: Report a bug or unexpected behavior in ZERTA
title: "[bug] "
labels: bug
---

### Summary
Briefly describe the issue.

### Steps to Reproduce
1. Launch ZERTA with flags: `zerta ...`
2. Perform action: ...
3. Observed behavior: ...

### Expected Behavior
What should have happened instead?

### Environment
- **ZERTA version (`zerta --version`):**
- **Install method:** `.deb` / `.tar.gz` / `AppImage` / AUR (`zerta-bin` or `zerta-git`) / built from source
- **OS & Display Server:** (e.g., Ubuntu 24.04 Wayland / Arch Linux X11)
- **GPU & Renderer:** (`--renderer auto` / `opengl` / `vulkan`)
- **Audio feature:** (`audio_feature=true` / `false` from `zerta --check-config`)

### Logs / Diagnostics
Paste relevant output from `RUST_LOG=info zerta ...` (or `RUST_BACKTRACE=1 zerta ...` for panics — ZERTA applies best-effort redaction, but double-check that no sensitive tokens/paths remain).
