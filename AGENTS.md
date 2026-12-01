# third_party/gpui: the vendored GPUI trees ([root AGENTS.md](../../AGENTS.md))

## Owns

Five trees, all members of the cargo workspace and used by both builds: `gpui-fast-core` (package `gpui-fast`, lib
`gpui`), `gpui-fast-linux`, `gpui-fast-wgpu`, `gpui-fast-windows` and `gpui-macos` (the widget kit, with five kit
crates inside it). Their manifests name no `ft-*` crate: the first-party crates depend on them, never the reverse.

## Entry points

- Root `Cargo.toml`: `[patch.crates-io]` points `gpui-fast`, `gpui-fast-windows`, `gpui-fast-linux` and
  `gpui-fast-wgpu` at their trees; `gpui-macos` and its `-base`, `-kit` and `-component` crates are
  `[workspace.dependencies]` paths. `ft-ui`, `ft-glass` and `ft-app` depend on `gpui-macos` with no target gate.
- Each tree's `PATCHES.md` lists its local changes. [UPSTREAM.md](UPSTREAM.md) says where each tree came from and has one
  row per change with what fails without it ("no check" when nothing does). It stays the reference.
- The gates that read the trees: `single-gpui-check`, `vendor-patch-check`, `shader-validate` (`checks_vendor.rs`) and
  `static-font-check` (`checks_assets.rs`), listed in [tools/xtask](../../tools/xtask/AGENTS.md).

## Commands

After a change: `make check` (the gates and clippy), `make test` and `make windows-check`. The trees serve both builds,
so a Linux pass alone is not enough.

## Invariants and traps

- A change to a tree gets its `PATCHES.md` line and its `UPSTREAM.md` row in the same change. Nothing fails without
  them: as to `PATCHES.md`, `vendor-patch-check` only checks that the five files exist, not that they hold your line.
- Tree code is outside the first-party checks: clippy runs with `--no-deps`, `make fmt-check` names the first-party
  crates only, and no make target or CI step runs a tree's own tests (`make test` runs the first-party crates).
- `Cargo.lock` holds exactly one `gpui-fast`, version 0.1.17. `single-gpui-check` carries that literal, so a GPUI
  upgrade changes the gate as well.
- The `gpui-pre-*` packages in `Cargo.lock` are the engine's own dependencies (`=0.3.12`, set in
  `third_party/gpui/gpui-fast-core/Cargo.toml`). The gate forbids six by name (`-platform`, `-wgpu`, `-windows`,
  `-linux`, `-web`, `-macos`), not the pattern: do not remove the others.
- `vendor-patch-check` also fails on a path starting with `../` in the root `Cargo.toml`, and when the marker text of a
  local patch is gone from a file it reads (`vendor_patch_check` lists them).
- `shader-validate` validates the WGSL of `gpui-fast-wgpu` with naga but only searches
  `third_party/gpui/gpui-fast-windows/src/shaders.hlsl` for nine names: no gate compiles the HLSL.
- `gpui-macos` is not a macOS build: removing or renaming it breaks `ft-ui`, `ft-glass` and `ft-app` on both systems.

## Read when

- [change-vendored-gpui](../../docs/solutions/workflow-issues/change-vendored-gpui.md): before the first edit in a tree
  and before the commit; the steps and what each gate holds.
- [gpui-macos-stays](../../docs/solutions/tooling-decisions/gpui-macos-stays.md): before proposing to remove, rename or
  slim `gpui-macos`.
