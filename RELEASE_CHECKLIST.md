# Release Checklist

## Pre-release

- [ ] All tests pass (`pnpm test:all`)
- [ ] TypeScript type check passes (`pnpm typecheck`)
- [ ] Lint check passes (`pnpm lint`)
- [ ] Rust clippy passes (`pnpm cargo:clippy`)
- [ ] Manual smoke test on Windows
- [ ] Update CHANGELOG.md
- [ ] Update version in package.json and src-tauri/Cargo.toml
- [ ] Commit all changes
- [ ] Create Git tag (`git tag v0.1.0`)
- [ ] Push tag (`git push origin v0.1.0`)

## Mobile Preview Quality Gates

- [ ] Mobile preview unit tests pass (`pnpm test -- tests/unit/ts/services/mobile_preview.test.ts`)
- [ ] Preview store tests pass (`pnpm test -- tests/unit/ts/stores/previewStore.test.ts`)
- [ ] Mobile preview component tests pass
- [ ] Manual testing: Preview panel opens/closes correctly
- [ ] Manual testing: QR code renders correctly when preview is ready
- [ ] Manual testing: Log panel shows preview output
- [ ] Manual testing: Preview start/stop/restart works
- [ ] Manual testing: Error recovery behavior works
- [ ] Manual testing: Phone frame UI renders correctly

## Build

- [ ] Run `pnpm tauri build` on Windows
- [ ] Verify MSI installer works
- [ ] Verify NSIS installer works
- [ ] Test installed application launches correctly
- [ ] Test auto-update check (if configured)
- [ ] Test mobile preview functionality in built app

## Release

- [ ] Create GitHub Release from tag
- [ ] Upload MSI and NSIS artifacts
- [ ] Write release notes from CHANGELOG
- [ ] Publish release
- [ ] Verify download links work

## Post-release

- [ ] Increment version to next dev version (e.g., 0.1.0 → 0.2.0-dev)
- [ ] Update CHANGELOG.md with new unreleased section
- [ ] Notify team/stakeholders
