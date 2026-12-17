# fasttalk-gpui

Standalone repository of Fast Talk's patched open-source GPUI (`longbridge/gpui-fast`) and `Rhein-Industries/gpui-macos` crates (Apache-2.0 / MIT).

## Owns

Five patched trees (10 Cargo packages) consumed by `YigMir/fasttalk-windows-linux` via a pinned 40-character commit SHA in `third_party/gpui.lock` and `Cargo.toml`:
`gpui-fast-core` (`gpui-fast`, lib `gpui`), `gpui-fast-linux`, `gpui-fast-wgpu`, `gpui-fast-windows`, and `gpui-macos` (plus its five `vendor/gpui-*` kit crates).
This repository is **PUBLIC**: never commit proprietary Fast Talk business logic, secrets, credentials, or non-open-source files.

## Entry points

- `Cargo.toml`: standalone workspace manifest with `[patch.crates-io]` for local verification.
- `UPSTREAM.md`: upstream baselines and patch inventory across all five trees.
- Each tree's `PATCHES.md`: change log required by `fasttalk-windows-linux`'s `xtask vendor-patch-check`.
- `assets/fonts/`: minimal SIL OFL 1.1 static TTF test fixtures for `gpui-fast-core` and `gpui-fast-wgpu` tests.

## Commands

- `cargo check --workspace` — verify all 10 crates compile cleanly on Linux.
- After landing a change here, bump `third_party/gpui.lock` and the `rev = "..."` pins in `YigMir/fasttalk-windows-linux` and run `make check`, `make test`, and `make windows-check` there.

## Invariants

- Every change to a tree gets a line in that tree's `PATCHES.md` and a row in `UPSTREAM.md` in the same commit.
- Keep `gpui-fast` at `0.1.17` unless intentionally upgrading and updating `fasttalk-windows-linux`'s `single-gpui-check`.
- Preserve all local patch markers verified by `fasttalk-windows-linux`'s `vendor-patch-check` and `shader-validate` (`windows-manifest-provided-by-host`, `WS_EX_NOACTIVATE`, no `VK_MENU`, no `Helvetica Neue` / `.SystemUIFont`, `Geist Mono`, `FT_ALLOW_SOFTWARE_RENDERER`, backdrop blur WGSL/HLSL entry points).
- `gpui-macos` is used unconditionally on both Linux and Windows; do not drop or platform-gate it out.
