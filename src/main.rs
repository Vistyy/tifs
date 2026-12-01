#![windows_subsystem = "windows"]

mod connection;
mod indicator;
mod settings;
mod startup;

use connection::Monitor;
use indicator::{Mark, presentation};
use settings::Dialog;
use std::{error::Error, fs, io, path::PathBuf, ptr, sync::Arc};
use tray_icon::{
    TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};
use windows_sys::{Win32::UI::WindowsAndMessaging::*, core::w};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn stop(slot: &mut Option<Monitor>) -> io::Result<()> {
    if let Some(mut monitor) = slot.take() {
        monitor.stop()?;
    }
    Ok(())
}

struct App {
    dialog: Dialog,
    tray: TrayIcon,
    path: PathBuf,
    active: Option<Monitor>,
    trial: Option<Monitor>,
    applied: Option<(Mark, String)>,
    tray_error: Option<String>,
}

impl App {
    fn open_settings(&mut self) -> Result<()> {
        if self.dialog.visible() {
            self.dialog.raise();
            return Ok(());
        }
        let host = self.active.as_ref().map(Monitor::host).unwrap_or_default();
        let failure = self
            .active
            .as_ref()
            .and_then(Monitor::failure)
            .map(|err| settings::connection_hint(host, err));
        let hint = if host.is_empty() {
            "Connect checks SSH and Herdr before saving the host."
        } else {
            "Your current connection stays active until a new connection passes the test."
        };
        self.dialog.show(
            host,
            self.tray_error
                .as_deref()
                .or(failure.as_deref())
                .unwrap_or(hint),
        )?;
        Ok(())
    }

    fn test_host(&mut self) -> Result<()> {
        if self.trial.is_some() {
            return Ok(());
        }
        let host = self.dialog.host();
        if !settings::valid_host(&host) {
            self.dialog.status(
                "Enter an SSH alias, hostname, or user@hostname. For a custom port, use an SSH alias.",
            )?;
            return Ok(());
        }
        self.dialog.status(&format!(
            "Connecting to {host} and reading the Herdr agent list..."
        ))?;
        self.dialog.testing(true)?;
        self.trial = Some(Monitor::new(host));
        Ok(())
    }

    fn check_trial(&mut self) -> Result<()> {
        let Some(trial) = self.trial.as_mut() else {
            return Ok(());
        };
        let Some(reading) = trial.poll()? else {
            return Ok(());
        };
        let result = match reading {
            Ok(_) => settings::save(&self.path, trial.host())
                .map_err(|e| format!("Connected, but couldn't save settings: {e}")),
            Err(reason) => {
                let reason = reason.clone();
                Err(settings::connection_hint(trial.host(), &reason))
            }
        };
        self.dialog.testing(false)?;
        match result {
            Ok(()) => {
                self.dialog.connected(trial.host())?;
                stop(&mut self.active)?;
                self.active = self.trial.take();
            }
            Err(message) => {
                self.dialog.status(&message)?;
                stop(&mut self.trial)?;
            }
        }
        Ok(())
    }

    fn tick(&mut self) -> Result<()> {
        self.check_trial()?;
        let next = match self.active.as_mut() {
            Some(monitor) => presentation(monitor.poll()?),
            None => (Mark::Offline, "Set up your Herdr connection".into()),
        };
        if self.applied.as_ref() != Some(&next) {
            let apply = || -> Result<()> {
                if self.applied.as_ref().map(|(mark, _)| *mark) != Some(next.0) {
                    self.tray.set_icon(Some(next.0.icon()?))?;
                }
                let tip =
                    String::from_utf16_lossy(&next.1.encode_utf16().take(126).collect::<Vec<_>>());
                self.tray.set_tooltip(Some(tip))?;
                Ok(())
            };
            match apply() {
                Ok(()) => {
                    self.applied = Some(next);
                    self.tray_error = None;
                }
                Err(err) => {
                    self.applied = None;
                    self.tray_error = Some(format!(
                        "The Windows tray is unavailable. Tifs will retry: {err}"
                    ));
                }
            }
        }
        Ok(())
    }

    fn messages(&mut self) -> Result<()> {
        let timer = unsafe { SetTimer(self.dialog.0, 1, 500, None) };
        if timer == 0 {
            return Err(io::Error::last_os_error().into());
        }
        let mut msg = MSG::default();
        loop {
            match unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) } {
                -1 => return Err(io::Error::last_os_error().into()),
                0 if msg.wParam == 0 => return Ok(()),
                0 => return Err("Couldn't deliver a settings action".into()),
                _ => (),
            }
            if msg.hwnd == self.dialog.0 {
                match msg.message {
                    WM_TIMER if msg.wParam == timer => {
                        self.tick()?;
                        continue;
                    }
                    settings::SHOW => {
                        self.open_settings()?;
                        continue;
                    }
                    settings::REFRESH_STARTUP => {
                        self.dialog.refresh_startup()?;
                        continue;
                    }
                    settings::TOGGLE_STARTUP => {
                        self.dialog.toggle_startup()?;
                        continue;
                    }
                    settings::SAVE => {
                        self.test_host()?;
                        continue;
                    }
                    settings::CLOSE => {
                        stop(&mut self.trial)?;
                        if self.active.is_none() {
                            return Ok(());
                        }
                        self.dialog.hide();
                        continue;
                    }
                    _ => (),
                }
            }
            if !self.dialog.handles(&msg) {
                unsafe {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    }
}

fn run() -> Result<()> {
    let Some(_instance) = settings::single_instance()? else {
        return Ok(());
    };
    let path = settings::config_path()?;
    let dialog = Dialog::new()?;
    let settings_item = MenuItem::new("Settings...", true, None);
    let id = settings_item.id().clone();
    let hwnd = dialog.0 as usize;
    MenuEvent::set_event_handler(Some(Arc::new(move |event| {
        if event.id == id && unsafe { PostMessageW(hwnd as _, settings::SHOW, 0, 0) } == 0 {
            unsafe { PostQuitMessage(1) };
        }
    })));
    let menu = Menu::with_items(&[
        &settings_item,
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::quit(Some("Quit")),
    ])?;
    TrayIconEvent::set_event_handler(Some(|_| {}));
    let tray = TrayIconBuilder::new()
        .with_icon(Mark::Offline.icon()?)
        .with_tooltip("Connecting")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?;
    let mut app = App {
        dialog,
        tray,
        path,
        active: None,
        trial: None,
        applied: None,
        tray_error: None,
    };
    match fs::read_to_string(&app.path) {
        Ok(host) if settings::valid_host(host.trim()) => {
            app.active = Some(Monitor::new(host.trim().to_owned()))
        }
        Ok(_) => app.dialog.show(
            "",
            "The saved alias is invalid. Test a new alias to replace it.",
        )?,
        Err(err) if err.kind() == io::ErrorKind::NotFound => app.open_settings()?,
        Err(err) => app
            .dialog
            .show("", &format!("Couldn't read the saved settings: {err}"))?,
    }
    let result = app.messages();
    let stop_trial = stop(&mut app.trial);
    let stop_active = stop(&mut app.active);
    stop_trial?;
    stop_active?;
    result
}

fn main() -> Result<()> {
    run().inspect_err(|err| {
        unsafe {
            MessageBoxW(
                ptr::null_mut(),
                settings::wide(&err.to_string()).as_ptr(),
                w!("Tifs"),
                MB_OK,
            )
        };
    })
}
