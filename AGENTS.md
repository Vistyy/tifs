# Working on Tifs

The indicator answers one question: is it time to go back to the terminal? Reflect Herdr's current state; don't invent a second unread history or infer what the user saw from desktop focus. A failed connection means disconnected, never all clear. The first target is a silent native Windows tray app in Rust. Use the user's SSH host alias; don't hard-code a host or store credentials.

If SSH fails, show disconnected and keep enough diagnostic context to explain why. Don't substitute an empty list of agents for a failed read. Verify recovery when the connection returns.

## Verify what the user experiences

- Use Cargo's compiler checks, rustfmt, Clippy, and tests for fast feedback. A Linux pass doesn't exercise Windows-only code. Build the Windows release executable you'll actually test.
- First milestone: launch that executable on Windows, observe the hollow icon at tray size, quit through the app, and verify the icon and process disappear. Once SSH is in use, also check that no child process is left behind.
- For live status changes, compare Herdr's reported state with the icon visible in Windows. Test a real completion, a pause for input, loss of the test connection, and recovery. Don't disturb the user's working terminal. An application log saying the icon changed isn't evidence that Windows displayed it.
- Measure performance on the Windows release build, including the cost of its SSH children. Record the workload and duration with idle CPU time, private memory, SSH launches, and time for a state change to become visible. Compare like runs before claiming an improvement.
- When the first milestone runs, use `create-verification-skill` to capture the working launch, observation, and cleanup steps. Use `create-formal-verification-skill` only for a property in actual code that ordinary tests can't settle. Report what each check proves and what remains unverified.
