# Tifs

Tifs is a quiet Windows tray indicator for [Herdr](https://herdr.dev). Glance at the mark to see whether to return to the terminal. There is no dashboard, sound, or notification banner.

## Install and connect

This personal release targets Windows 11 x64.

1. Double-click **TifsSetup.exe**. It installs Tifs for your account, adds it to Start, and opens it. No administrator access or certificate import is required. This personal build is unsigned, so Windows may warn about an unknown publisher or block it under a stricter policy.
2. Under **SSH host**, choose a listed alias or type any SSH alias or host such as `user@hostname`. Choose **Connect**. Tifs tests authentication and reads Herdr's agent list before saving the connection. A failed test leaves any previous connection intact.
3. To launch Tifs automatically for your account, check **Start Tifs when I sign in**. The checkbox changes the startup registration immediately, independently of **Connect**. Windows can still block it under **Settings → Apps → Startup**. Choose **Done**. Look by the clock or under **Show hidden icons**. Drag Tifs to the main tray if you want to keep it visible.

| Mark | Meaning |
| --- | --- |
| Hollow gray ring | Connected. No agent is reported working, finished, or waiting. |
| Muted yellow dot | At least one agent is working and none is finished or waiting. |
| Sage dot | A turn finished and Herdr still marks it unseen. |
| Dusty red square | An agent is waiting for input. This takes precedence over finished turns. |
| Slashed gray ring | Not connected. The agent state is unknown. |

Herdr decides when a turn is seen; Tifs doesn't maintain another unread list. Hover for counts or a connection diagnostic. Right-click for **Settings** or **Quit**. Opening Tifs from Start while it's already running also opens Settings.

## What the connection uses

Tifs uses the Windows **OpenSSH Client** and the default Herdr TUI session reached by a noninteractive SSH command. It doesn't select a named Herdr session. The remote host needs `herdr`, `sh`, `sleep`, and `timeout` with `-k` support. Tested with Herdr 0.9.5 on Linux. Tifs waits two seconds between reads on one SSH connection and reconnects if the connection drops.

If setup can't connect, check the same route in PowerShell, replacing `devbox` with your alias:

```powershell
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -T -S none -o BatchMode=yes -o StrictHostKeyChecking=yes -o ClearAllForwardings=yes -o ForwardAgent=no devbox "sh -c 'timeout -k 1 8 herdr --session default agent list'"
```

The returned agents should be the ones you want to monitor. Use an alias that accepts a remote command, not one that specifies its own `RemoteCommand`. Tifs won't accept an unknown host key or prompt for a password. For a new host, verify its fingerprint with the administrator and connect once using Windows OpenSSH before retrying. The picker suggests simple `Host` aliases in your main SSH config; aliases from included files can be typed. Credentials and trust stay with OpenSSH; Tifs saves only the validated host in `%LOCALAPPDATA%\Tifs\host.txt`.

## Update or uninstall

If you already installed Tifs with **TifsSetup.exe**, quit Tifs from its tray menu and run the new installer. Don't uninstall first. Setup uses the same install location and leaves your saved SSH host and sign-in choice alone.

To remove Tifs, quit it, then use **Settings → Apps → Installed apps → Tifs → Uninstall**. This removes its Start entry and its own startup registration. It leaves your SSH configuration and saved host alone.
