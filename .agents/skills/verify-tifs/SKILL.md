---
name: verify-tifs
description: Verify the Windows Tifs release against real Herdr state. Use for SSH setup, tray marks and counts, disconnect recovery, or checking that Quit removes the icon and the SSH child. Not for Linux-only parser tests.
---

# Verify Tifs on Windows

Read [the feature map](features/README.md) for the case under test. Use a Windows desktop with Explorer and OpenSSH, and a Unix host with a running Herdr session. Prefer a test-owned Herdr session. Don't focus, mark seen, block, or close somebody else's agent to manufacture evidence.

## Launch and doctor

Build and package using AGENTS.md. Compare the SHA-256 of the release executable on devbox with the installed `%LOCALAPPDATA%\Programs\Tifs\tifs.exe` on Windows (`sha256sum` and `Get-FileHash`). Use the installer and connection window in README.md. For fresh-install and uninstall tests use a disposable profile; don't reset somebody's existing settings or pin.

Obtain the PID and executable path with the desktop driver or `Get-Process tifs`. Confirm the live button belongs to this build, not a temp copy. Record the PID, path and start time. Verify the default Herdr session with the README preflight and compare its pane IDs to the observer's. An observer inheriting a named session or custom socket can see different agents.

## Drive and observe

On the Herdr host, run `python3 watch.py` from this skill directory. It records only changes in the independent agent list, including pane IDs and completion sequences. Save its stdout in a fresh evidence directory outside Git. A nonzero exit means the source couldn't be observed, not that no agents need attention.

Use the real Explorer tray. Open **Show hidden icons** if needed, identify the Tifs button by its mark and the expected current status, then capture its label and a cropped image. The tooltip is the status itself, with no `Tifs:` prefix. With Cua, list Explorer windows, inspect **System tray overflow window.** for the expected status, and refresh that window after each transition. Don't mistake the accessibility label for proof a hover popup was drawn. Follow the relevant feature recipe. Don't record unrelated desktop content.

## Cleanup

Record the current SSH child immediately before Quit; reconnect replaces it. Use Quit in the tray. Check the app PID and that final child PID are gone, and the Tifs button disappears. Don't kill arbitrary SSH processes. If Quit cannot be exercised, report that rather than substituting a force-stop as proof. Stop the observer with Ctrl+C; retain the transcript and cropped images outside the repo.
