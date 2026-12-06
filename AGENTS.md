# Ruckshot engineering instructions

Rust/Bevy arcade extraction roguelite. Use the Rust pin in `.tool-versions`; pin Bevy in Cargo.toml. Keep gameplay simulation fixed-step, presentation separate, content data-driven and plugins modular. Prefer stable content IDs and independently seeded generation streams. No networking implementation in M0.

Use conventional commits, reviewable PRs (never push to main), tests and documentation. Run cargo fmt --all -- --check, cargo clippy --all-targets -- -D warnings, cargo test and cargo build once the application exists. Keep docs in docs/ using nebula-md conventions. Do not commit generated builds. See roadmap issue #1.
