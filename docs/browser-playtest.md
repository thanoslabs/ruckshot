# Browser playtesting

Install the pinned Rust toolchain, add the wasm32-unknown-unknown target, and install Trunk 0.21.14 with cargo install trunk --version 0.21.14 --locked.

Run trunk serve from the repository root, then open http://localhost:8080.

Repository settings: Pages > Build and deployment > Source > GitHub Actions.
The Web build workflow publishes static files to gh-pages; Deploy Pages uploads that branch as a Pages artifact. The deploy workflow must exist on main before workflow_run triggers work.

Main: https://thanoslabs.github.io/ruckshot/
Trusted same-repository PRs: /ruckshot/previews/pr-N/
Fork PRs build artifacts only. Preview cleanup runs on PR close.
Browser builds are public when Pages is public; do not embed secrets.
The browser requires WebGL2 and keyboard/mouse. Native remains the primary target.
