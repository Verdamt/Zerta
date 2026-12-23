## Summary
<!-- Briefly describe what this PR changes and why. -->

## Type of Change
- [ ] Bug fix
- [ ] Security hardening (`crates/security`, paste/quoting, filesystem, CI/supply-chain)
- [ ] UI / UX (`crates/ui`, themes, layout, 3D WGSL globe)
- [ ] Terminal / Telemetry (`crates/terminal`, `crates/system_monitor`, `crates/network_monitor`)
- [ ] Packaging / CI / Documentation / Website

## Verification Checklist
- [ ] `cargo fmt --all -- --check` passes cleanly
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes with zero warnings
- [ ] `cargo test --workspace` passes (including `phase8_security_audit` and `fish` quoting tests)
- [ ] `#![forbid(unsafe_code)]` preserved across all workspace crates
- [ ] Strict offline-first invariant preserved (`0` unsolicited outbound network requests, `0` listening sockets)
- [ ] No personal paths, usernames, workstation specs, or credentials included
