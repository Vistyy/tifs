# Build the Windows installer

From the project root on devbox:

```sh
nix-shell --run 'cargo build --release --locked && makensis installer/tifs.nsi'
```

The release file is `target/TifsSetup.exe`. It contains the x64 app and uninstaller. Share only this file. For a new release, update the version in `Cargo.toml` and the executable manifest, and refresh `Cargo.lock` before the locked build. NSIS reads the Installed apps version from `Cargo.toml`.

Use a disposable Windows account to test the exact installer. Check a fresh install and an in-place update from the previous EXE; compare the installed `tifs.exe` hash with the release build. Follow the [sign-in and uninstall checks](../.agents/skills/verify-tifs/features/connection.md). This is an unsigned personal build, not a Microsoft Store release.
