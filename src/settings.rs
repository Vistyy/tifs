use std::{
    env, fs, io,
    os::windows::io::{FromRawHandle, OwnedHandle},
    path::{Path, PathBuf},
    ptr,
};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND},
        Graphics::Gdi::{
            COLOR_WINDOW, CreateFontIndirectW, DeleteObject, GetObjectW, GetSysColorBrush, HFONT,
            LOGFONTW, SetBkMode, TRANSPARENT,
        },
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{
            Controls::{BST_CHECKED, BST_UNCHECKED, CheckDlgButton, IsDlgButtonChecked},
            Input::KeyboardAndMouse::{EnableWindow, SetFocus},
            WindowsAndMessaging::*,
        },
    },
    core::w,
};

pub const SHOW: u32 = WM_APP + 1;
pub const SAVE: u32 = WM_APP + 2;
pub const CLOSE: u32 = WM_APP + 3;
pub const TOGGLE_STARTUP: u32 = WM_APP + 4;
pub const REFRESH_STARTUP: u32 = WM_APP + 5;
const STARTUP: i32 = 1006;
const STARTUP_HINT: i32 = 1007;
const HOST: i32 = 1001;
const STATUS: i32 = 1002;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn valid_host(host: &str) -> bool {
    let destination = match host.split_once('@') {
        Some((user, dest)) if !user.is_empty() && !dest.contains('@') => dest,
        Some(_) => return false,
        None => host,
    };
    !destination.is_empty()
        && !destination.starts_with('-')
        && (!destination.contains(':') || destination.parse::<std::net::Ipv6Addr>().is_ok())
        && host.len() <= 255
        && !host.starts_with('-')
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_@:".contains(&b))
}

pub fn connection_hint(host: &str, reason: &str) -> String {
    let lower = reason.to_ascii_lowercase();
    if lower.contains("could not resolve hostname") {
        format!("Couldn't find {host}. Check the SSH alias or host address, then try again.")
    } else if lower.contains("host key verification failed") {
        format!(
            "Host identity isn't trusted. Verify {host} with Windows OpenSSH before connecting."
        )
    } else if lower.contains("permission denied") {
        format!(
            "SSH couldn't sign in to {host}. Check the account and key used by Windows OpenSSH."
        )
    } else {
        format!("Not saved. {}", reason.replace(['\r', '\n'], " "))
    }
}

pub fn config_path() -> io::Result<PathBuf> {
    Ok(PathBuf::from(
        env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("LOCALAPPDATA is missing"))?,
    )
    .join("Tifs")
    .join("host.txt"))
}

pub fn save(path: &Path, host: &str) -> io::Result<()> {
    fs::create_dir_all(
        path.parent()
            .ok_or_else(|| io::Error::other("Missing settings directory"))?,
    )?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, host)?;
    fs::rename(tmp, path)
}

pub fn single_instance() -> io::Result<Option<OwnedHandle>> {
    let raw = unsafe { CreateMutexW(ptr::null(), 0, w!("Local\\Tifs.Tray")) };
    let status = unsafe { GetLastError() };
    if raw.is_null() {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    let guard = unsafe { OwnedHandle::from_raw_handle(raw) };
    if status == ERROR_ALREADY_EXISTS {
        let existing = unsafe { FindWindowW(w!("#32770"), w!("Tifs settings")) };
        if !existing.is_null() && unsafe { PostMessageW(existing, SHOW, 0, 0) } == 0 {
            return Err(io::Error::last_os_error());
        }
        return Ok(None);
    }
    Ok(Some(guard))
}

unsafe extern "system" fn procedure(hwnd: HWND, message: u32, wp: usize, _: isize) -> isize {
    let action = match message {
        WM_INITDIALOG => return 1,
        WM_CTLCOLORDLG | WM_CTLCOLORSTATIC => unsafe {
            if message == WM_CTLCOLORSTATIC {
                SetBkMode(wp as _, TRANSPARENT as i32);
            }
            return GetSysColorBrush(COLOR_WINDOW) as isize;
        },
        WM_ACTIVATE if (wp & 0xffff) != WA_INACTIVE as usize => {
            unsafe { PostMessageW(hwnd, REFRESH_STARTUP, 0, 0) };
            return 0;
        }
        WM_CLOSE => CLOSE,
        WM_COMMAND => match (wp & 0xffff) as i32 {
            STARTUP if (wp >> 16) == BN_CLICKED as usize => TOGGLE_STARTUP,
            IDOK => SAVE,
            IDCANCEL => CLOSE,
            _ => return 0,
        },
        _ => return 0,
    };
    if unsafe { PostMessageW(hwnd, action, 0, 0) } == 0 {
        unsafe { PostQuitMessage(1) };
    }
    1
}

pub struct Dialog(pub HWND, HFONT);
impl Drop for Dialog {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
            DeleteObject(self.1);
        }
    }
}
impl Dialog {
    pub fn new() -> io::Result<Self> {
        let module = unsafe { GetModuleHandleW(ptr::null()) };
        let hwnd = unsafe {
            CreateDialogParamW(
                module,
                201usize as *const u16,
                ptr::null_mut(),
                Some(procedure),
                0,
            )
        };
        if hwnd.is_null() {
            return Err(io::Error::last_os_error());
        }
        let font = unsafe {
            let base = SendMessageW(hwnd, WM_GETFONT, 0, 0);
            let mut spec = LOGFONTW::default();
            if GetObjectW(
                base as _,
                size_of::<LOGFONTW>() as i32,
                (&mut spec as *mut LOGFONTW).cast(),
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            spec.lfHeight = spec.lfHeight * 17 / 10;
            spec.lfWeight = 600;
            let font = CreateFontIndirectW(&spec);
            if font.is_null() {
                return Err(io::Error::last_os_error());
            }
            SendMessageW(GetDlgItem(hwnd, 1003), WM_SETFONT, font as usize, 1);
            SendMessageW(GetDlgItem(hwnd, HOST), CB_LIMITTEXT, 255, 0);
            font
        };
        Ok(Self(hwnd, font))
    }
    pub fn text(&self, id: i32, text: &str) -> io::Result<()> {
        if unsafe { SetDlgItemTextW(self.0, id, wide(text).as_ptr()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    pub fn status(&self, text: &str) -> io::Result<()> {
        self.text(STATUS, text)
    }
    pub fn refresh_startup(&self) -> io::Result<()> {
        let setting = crate::startup::is_registered();
        let check = if matches!(setting, Ok(true)) {
            BST_CHECKED
        } else {
            BST_UNCHECKED
        };
        unsafe {
            CheckDlgButton(self.0, STARTUP, check);
            EnableWindow(GetDlgItem(self.0, STARTUP), i32::from(setting.is_ok()));
        }
        match setting {
            Ok(true) => self.text(
                STARTUP_HINT,
                "Registered. If Tifs doesn't start, check Windows Settings > Apps > Startup.",
            ),
            Ok(false) => self.text(STARTUP_HINT, "Tifs has not requested startup at sign-in."),
            Err(e) => self.text(
                STARTUP_HINT,
                &format!("Start at sign-in is unavailable: {e}"),
            ),
        }
    }

    pub fn toggle_startup(&self) -> io::Result<()> {
        let enable = unsafe { IsDlgButtonChecked(self.0, STARTUP) } != BST_CHECKED;
        let change = crate::startup::set_registered(enable);
        self.refresh_startup()?;
        if let Err(e) = change {
            self.text(
                STARTUP_HINT,
                &format!("Couldn't change start at sign-in: {e}"),
            )?;
        }
        Ok(())
    }

    pub fn host(&self) -> String {
        let mut buf = [0u16; 256];
        let n = unsafe { GetDlgItemTextW(self.0, HOST, buf.as_mut_ptr(), buf.len() as i32) };
        String::from_utf16_lossy(&buf[..n as usize])
            .trim()
            .to_owned()
    }
    pub fn show(&mut self, host: &str, status: &str) -> io::Result<()> {
        unsafe {
            for id in [HOST, 1005, IDOK] {
                ShowWindow(GetDlgItem(self.0, id), SW_SHOW);
            }
            SendMessageW(self.0, DM_SETDEFID, IDOK as usize, 0);
        }
        self.text(
            1003,
            if host.is_empty() {
                "Connect to Herdr"
            } else {
                "Your connection"
            },
        )?;
        self.text(1004,"Choose an OpenSSH host or enter its address. Tifs reads agent status; your credentials stay with OpenSSH.")?;
        let combo = unsafe { GetDlgItem(self.0, HOST) };
        unsafe {
            SendMessageW(combo, CB_RESETCONTENT, 0, 0);
        }
        let mut aliases = Vec::new();
        let mut hint = status.to_owned();
        if let Some(home) = env::var_os("USERPROFILE") {
            match fs::read_to_string(PathBuf::from(home).join(".ssh").join("config")) {
                Ok(config) => {
                    for line in config.lines() {
                        let mut fields = line
                            .split('#')
                            .next()
                            .unwrap_or_default()
                            .split_whitespace();
                        if fields
                            .next()
                            .is_some_and(|field| field.eq_ignore_ascii_case("Host"))
                        {
                            aliases.extend(
                                fields.filter(|field| valid_host(field)).map(str::to_owned),
                            );
                        }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => {
                    hint = format!("Couldn't list SSH aliases: {e}. You can still enter a host.")
                }
            }
        }
        aliases.sort();
        aliases.dedup();
        for alias in &aliases {
            if unsafe { SendMessageW(combo, CB_ADDSTRING, 0, wide(alias).as_ptr() as isize) } < 0 {
                return Err(io::Error::other("Couldn't list the SSH aliases"));
            }
        }
        self.text(
            HOST,
            if host.is_empty() && aliases.len() == 1 {
                &aliases[0]
            } else {
                host
            },
        )?;
        self.status(&hint)?;
        self.refresh_startup()?;
        self.testing(false)?;
        self.text(IDCANCEL, "Close")?;
        unsafe {
            ShowWindow(self.0, SW_SHOWNORMAL);
            SetForegroundWindow(self.0);
            SetFocus(GetDlgItem(self.0, HOST));
        }
        Ok(())
    }
    pub fn connected(&self, host: &str) -> io::Result<()> {
        self.text(1003, "You're connected")?;
        self.text(1004,&format!("Tifs is now monitoring Herdr on {host}. Your connection is saved for the next launch."))?;
        for id in [HOST, 1005, IDOK] {
            unsafe {
                ShowWindow(GetDlgItem(self.0, id), SW_HIDE);
            }
        }
        self.status("Look near the clock. If the mark is under Show hidden icons, drag it into the main tray to keep it visible.")?;
        self.text(IDCANCEL, "Done")?;
        unsafe {
            SendMessageW(self.0, DM_SETDEFID, IDCANCEL as usize, 0);
            SetFocus(GetDlgItem(self.0, IDCANCEL));
        }
        Ok(())
    }
    pub fn testing(&self, yes: bool) -> io::Result<()> {
        self.text(IDOK, if yes { "Connecting..." } else { "Connect" })?;
        unsafe {
            for id in [HOST, IDOK] {
                EnableWindow(GetDlgItem(self.0, id), i32::from(!yes));
            }
        }
        Ok(())
    }
    pub fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.0) != 0 }
    }
    pub fn raise(&self) {
        unsafe {
            ShowWindow(self.0, SW_RESTORE);
            SetForegroundWindow(self.0);
        }
    }
    pub fn hide(&self) {
        unsafe {
            ShowWindow(self.0, SW_HIDE);
        }
    }
    pub fn handles(&self, msg: &MSG) -> bool {
        unsafe { IsWindowVisible(self.0) != 0 && IsDialogMessageW(self.0, msg) != 0 }
    }
}
