use std::{env, ffi::OsString, fs, io, path::PathBuf};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE},
    transaction::Transaction,
    types::ToRegValue,
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "Tifs";

fn command() -> io::Result<OsString> {
    let installation = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Tifs",
        KEY_QUERY_VALUE,
    )?;
    let directory: OsString = installation.get_value("InstallLocation")?;
    let installed = PathBuf::from(directory).join("tifs.exe");
    if fs::canonicalize(&installed)? != fs::canonicalize(env::current_exe()?)? {
        return Err(io::Error::other(
            "Open the installed copy of Tifs to change startup",
        ));
    }
    let mut command = OsString::from("\"");
    command.push(installed);
    command.push("\"");
    Ok(command)
}

fn registered(key: &RegKey, command: &OsString) -> io::Result<bool> {
    match key.get_raw_value(NAME) {
        Ok(value) if value == command.to_reg_value() => Ok(true),
        Ok(_) => Err(io::Error::other(
            "A different Tifs startup entry already exists",
        )),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn is_registered() -> io::Result<bool> {
    let command = command()?;
    match RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN, KEY_QUERY_VALUE) {
        Ok(key) => registered(&key, &command),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn set_registered(enabled: bool) -> io::Result<()> {
    let command = command()?;
    let transaction = Transaction::new()?;
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey_transacted_with_flags(
        RUN,
        &transaction,
        KEY_QUERY_VALUE | KEY_SET_VALUE,
    )?;
    if registered(&key, &command)? != enabled {
        if enabled {
            key.set_value(NAME, &command)?;
        } else {
            key.delete_value(NAME)?;
        }
    }
    drop(key);
    transaction.commit()
}
