# Windows Terminal Admin

A lightweight, zero-console-flash **Rust** launcher that gives you a dedicated taskbar/Start Menu icon to open **Windows Terminal** with **Highest (Administrator) privileges** on demand via Windows Task Scheduler — with no UAC prompt after installation.

## Features

- **No UAC prompt on launch**: Registers an on-demand `\WindowsTerminalAdmin` Task Scheduler entry with `RunLevel: HighestAvailable` and `InteractiveToken`.
- **Zero console flash**: Built with `#![windows_subsystem = "windows"]` and `CREATE_NO_WINDOW`.
- **Pinnable to the Windows 11 taskbar**: Ships as a native executable (`wt-admin.exe`) with a distinct badged Windows Terminal Admin icon embedded.
- **Parallel instances & no timeout**: Configured with `MultipleInstancesPolicy: Parallel`, `ExecutionTimeLimit: PT0S`, and battery-friendly settings.
- **Clean MSI & NSIS installers**: Automatically registers `\WindowsTerminalAdmin` on install and removes it on uninstall.

## Installation

Download the latest `-setup.exe` (NSIS) or `.msi` (WiX) from the [Releases](https://github.com/madbeat14/windows-terminal-admin/releases) page and run it.

After installing, search for **Windows Terminal (Admin)** in the Start Menu and select **Pin to taskbar** (or pin the Start Menu shortcut directly).

## CLI Usage

```powershell
# Launch elevated Windows Terminal (default when clicked)
wt-admin.exe

# Register / update the \WindowsTerminalAdmin scheduled task (requires elevation)
wt-admin.exe --install-task

# Remove the \WindowsTerminalAdmin scheduled task (requires elevation)
wt-admin.exe --uninstall-task

# Check whether the scheduled task is registered (exit code 0 = present)
wt-admin.exe --status
```

## Building from Source

```powershell
cargo test
cargo build --release
.\installer\build-installers.ps1
```

This produces:
- `target\release\wt-admin.exe`
- `target\release\bundle\msi\Windows-Terminal-Admin_<version>_x64_en-US.msi`
- `target\release\bundle\nsis\Windows-Terminal-Admin_<version>_x64-setup.exe`
