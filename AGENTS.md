# Working on Tifs

The indicator answers one question: is it time to go back to the terminal? Reflect Herdr's current state; don't invent a second unread history or infer what the user saw from desktop focus. A failed connection means disconnected, never all clear. The first target is a silent native Windows tray app in Rust. Use the user's SSH host alias; don't hard-code a host or store credentials.

If SSH fails, show disconnected and keep enough diagnostic context to explain why. Don't substitute an empty list of agents for a failed read. Verify recovery when the connection returns.

## Build on devbox

Enter `nix-shell` from the project root. It targets 64-bit Windows. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo build --release --locked`. Run `makensis installer/tifs.nsi` to package `target/TifsSetup.exe`. Test the installed copy, not a differently named executable in Temp; Explorer associates tray preferences with the installed application.

## Verify what the user experiences

- Use Cargo's compiler checks, rustfmt, Clippy, and tests for fast feedback. A Linux pass doesn't exercise Windows-only code. Build the Windows release executable you'll actually test.
- Launch the installed app on Windows and connect to a working host through Settings. Check the tray mark and tooltip against Herdr. Right-click, choose Quit, and verify the icon, app process, and its SSH child disappear.
- For live status changes, compare Herdr's reported state with the icon visible in Windows. Test a real completion, a pause for input, loss of the test connection, and recovery. Don't disturb the user's working terminal. An application log saying the icon changed isn't evidence that Windows displayed it.
- Measure performance on the Windows release build, including the cost of its SSH children. Record the workload and duration with idle CPU time, private memory, SSH launches, and time for a state change to become visible. Compare like runs before claiming an improvement.
- Use [verify-tifs](.agents/skills/verify-tifs/SKILL.md) for the live Windows check. Run the independent parser tests on devbox with `cargo test --locked --target x86_64-unknown-linux-gnu --lib`. Use `create-formal-verification-skill` only for a property in actual code that ordinary tests can't settle. Report what remains unverified.
