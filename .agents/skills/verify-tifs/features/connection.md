# Connect, recover and quit

## Sub-features

- Launch with a host alias, show when the state is unavailable, recover without restarting, and quit cleanly.

## How to get to it (user POV)

Run the installer. In Tifs settings choose an SSH alias and click Connect. Open Settings again from the tray or Start menu. Open the mark's context menu and select Quit.

## Driving it with Explorer

Preconditions: identify the test app PID, path and its SSH child. In PowerShell, after identifying `$App = Get-Process tifs`, `Get-CimInstance Win32_Process -Filter "ParentProcessId = $($App.Id)"` shows the children. Don't confuse Tifs's SSH connection with your terminal's.

- In a fresh profile run TifsSetup.exe. Expect a Start menu shortcut, a per-user uninstall entry, and a connection window. Test blank input, an unreachable alias, then a working alias. Confirm the success page names the host and the saved value survives relaunch. Reopen Settings and confirm a failed change does not replace the working host.
- Interrupt **only the verified test connection**. Capture the slashed ring and diagnostic. Wait for a new SSH session with the same Tifs PID and confirm the mark agrees with the current agent list.
- Open the actual Quit menu, select Quit, check the app and its current SSH child (identified immediately before Quit) are gone, then check the icon is gone. When using Cua, an invalid popup handle after selecting Quit may mean the app already exited; read the process list before retrying.

## Start at sign-in (disposable Windows account)

Never sign out a user's active session for these checks.

1. Before entering an SSH host, check that **Start Tifs when I sign in** is off. Enable it, close Settings, reopen Tifs from Start, and check that the choice persisted. A copy launched outside the installed directory must not change this installation's registration.
2. Quit, sign out, then sign in without launching Tifs manually. Check the installed executable's hash, new process, and tray icon. Disable startup, quit and repeat sign-in: the app must not launch.
3. Connect to a working host in the previous installed version and record its saved alias. Enable startup, quit, update without uninstalling, confirm the same saved alias, and quit the copy launched by Setup. Verify automatic launch of the updated binary at the next sign-in. Quit before uninstalling; verify the startup entry is absent and Tifs doesn't launch at the following sign-in.
4. Start each ownership test with a fresh install and opt in. Record the Run value's type and raw bytes before uninstall. An exact owned value must be gone afterward. Repeat with a different same-length command, a soft hyphen in the filename, an expandable string of the same path, and extra data after the terminator. For each replacement, Settings must show an unchecked, unavailable checkbox; uninstall must leave its type and bytes unchanged.
5. Turn Tifs off in **Windows Settings → Apps → Startup** while the old app has requested sign-in. Update without uninstalling, quit, sign out and sign in. Windows must still block startup even though Tifs shows its request as registered.
6. In separate disposable profiles, test a startup key with denied reads and an owned value with denied writes. Uninstall must report the error before removing the installed app. Restore access and retry. If uninstall is interrupted after the files are gone but before the Installed apps entry is removed, rerun Setup to repair the installation, then uninstall it.

## Gotchas

An SSH prompt in a regular terminal is not proof of unattended authentication. Check BatchMode and strict host-key checking. A stale PID alone doesn't identify a process after Windows reuses it. Never interrupt the network adapter, the Herdr server or a shared terminal to test a client reconnect.
