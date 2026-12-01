Unicode true
RequestExecutionLevel user
Name "Tifs"
OutFile "../target/TifsSetup.exe"
InstallDir "$LOCALAPPDATA\Programs\Tifs"
Icon "../assets/tifs.ico"
UninstallIcon "../assets/tifs.ico"
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!define ERROR_FILE_NOT_FOUND 2
!define ERROR_MORE_DATA 234
!searchparse /file "../Cargo.toml" 'version = "' TIFS_VERSION '"'
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tifs"
Caption "Installing Tifs"
BrandingText " "
AutoCloseWindow true
ShowInstDetails nevershow
!define MUI_INSTFILESPAGE_HEADER_TEXT "Installing Tifs"
!define MUI_INSTFILESPAGE_HEADER_SUBTEXT "Adding Tifs to your Start menu."
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var TifsLock
!macro LockTifs
    System::Call 'kernel32::CreateMutexW(p 0, i 0, w "Local\Tifs.Tray") p.r0 ?e'
    Pop $1
    StrCpy $TifsLock $0
    ${If} $0 P= 0
    ${OrIf} $1 = 183
        MessageBox MB_OK|MB_ICONINFORMATION "Quit Tifs or wait for the other setup operation to finish, then try again." /SD IDOK
        SetErrorLevel 1
        Abort
    ${EndIf}
!macroend

Function .onInit
    SetShellVarContext current
    !insertmacro LockTifs
    StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Tifs"
    ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "InstallLocation"
    StrCmp $0 "$INSTDIR" ready
    StrCmp $0 "" 0 conflict
    IfFileExists "$INSTDIR\tifs.exe" conflict
    IfFileExists "$INSTDIR\Uninstall.exe" conflict
    IfFileExists "$SMPROGRAMS\Tifs.lnk" conflict ready
  conflict:
    MessageBox MB_OK|MB_ICONSTOP "A Tifs file or registration already exists outside this installation. Setup won't overwrite it." /SD IDOK
    Abort
  ready:
FunctionEnd

Section "Tifs"
    ClearErrors
    WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
    IfErrors install_failed
    SetOutPath "$INSTDIR"
    File "../target/x86_64-pc-windows-gnu/release/tifs.exe"
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "Tifs"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\tifs.exe,0"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${TIFS_VERSION}"
    CreateShortcut "$SMPROGRAMS\Tifs.lnk" "$INSTDIR\tifs.exe"
    IfErrors install_failed done
  install_failed:
    Abort "Installation incomplete. Resolve the file or registry error and run Setup again."
  done:
SectionEnd

Function .onInstSuccess
    System::Call 'kernel32::CloseHandle(p $TifsLock)'
    IfSilent done
    Exec '"$INSTDIR\tifs.exe"'
    IfErrors 0 done
    MessageBox MB_OK|MB_ICONINFORMATION "Tifs is installed. Open it from the Start menu to connect."
  done:
FunctionEnd

Function un.onInit
    SetShellVarContext current
    ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "InstallLocation"
    StrCmp $0 "$INSTDIR" 0 wrong_location
    StrCmp $INSTDIR "$LOCALAPPDATA\Programs\Tifs" registered
  wrong_location:
    MessageBox MB_OK|MB_ICONSTOP "This is not the registered Tifs installation." /SD IDOK
    Abort
  registered:
    StrCpy $INSTDIR $0
    !insertmacro LockTifs
FunctionEnd

Function un.MatchStartup
    StrCpy $0 0
    StrCpy $3 '"$INSTDIR\tifs.exe"'
    StrLen $4 $3
    IntOp $4 $4 + 1
    IntOp $4 $4 * 2
    System::Alloc $4
    Pop $5
    StrCmp $5 0 close_failed
    System::Call 'advapi32::RegQueryValueExW(p r1, w "Tifs", p 0, *i .r6, p r5, *i r4r7) i.r2'
    ${If} $2 = 0
    ${AndIf} $6 = 1
    ${AndIf} $7 = $4
        System::Call 'msvcrt::memcmp(p r5, w r3, p r4) i.r8 ?c'
        ${If} $8 = 0
            StrCpy $0 1
        ${EndIf}
    ${EndIf}
    System::Free $5
    StrCmp $2 ${ERROR_FILE_NOT_FOUND} done
    StrCmp $2 ${ERROR_MORE_DATA} done
    StrCmp $2 0 done
  close_failed:
    StrCpy $0 -1
  done:
FunctionEnd

Section "Uninstall"
    StrCpy $R0 0
    System::Call 'advapi32::RegOpenKeyExW(p 0x80000001, w "Software\Microsoft\Windows\CurrentVersion\Run", i 0, i 1, *p .r1) i.r2'
    StrCmp $2 ${ERROR_FILE_NOT_FOUND} remove_image
    StrCmp $2 0 0 startup_failed
    Call un.MatchStartup
    System::Call 'advapi32::RegCloseKey(p r1)'
    StrCmp $0 -1 startup_failed
    StrCmp $0 1 0 remove_image
    System::Call 'ktmw32::CreateTransaction(p 0, p 0, i 0, i 0, i 0, i 0, p 0) p.R0'
    StrCmp $R0 -1 startup_failed
    System::Call 'advapi32::RegOpenKeyTransactedW(p 0x80000001, w "Software\Microsoft\Windows\CurrentVersion\Run", i 0, i 3, *p .r1, p R0, p 0) i.r2'
    StrCmp $2 ${ERROR_FILE_NOT_FOUND} remove_image
    StrCmp $2 0 0 startup_failed
    Call un.MatchStartup
    ${If} $0 = 1
        System::Call 'advapi32::RegDeleteValueW(p r1, w "Tifs") i.r2'
    ${ElseIf} $0 = 0
        StrCpy $2 0
    ${Else}
        StrCpy $2 -1
    ${EndIf}
    System::Call 'advapi32::RegCloseKey(p r1)'
    StrCmp $2 0 0 startup_failed
  remove_image:
    Delete "$INSTDIR\tifs.exe"
    IfFileExists "$INSTDIR\tifs.exe" uninstall_failed
    ${If} $R0 P<> 0
        System::Call 'ktmw32::CommitTransaction(p R0) i.r2'
        StrCmp $2 0 startup_failed
        System::Call 'kernel32::CloseHandle(p R0)'
        StrCpy $R0 0
    ${EndIf}
    Delete "$SMPROGRAMS\Tifs.lnk"
    IfFileExists "$SMPROGRAMS\Tifs.lnk" uninstall_failed
    Delete "$INSTDIR\Uninstall.exe"
    IfFileExists "$INSTDIR\Uninstall.exe" uninstall_failed
    ClearErrors
    DeleteRegKey HKCU "${UNINSTALL_KEY}"
    IfErrors registry_failed
    RMDir "$INSTDIR"
    Goto done
  registry_failed:
    SetErrorLevel 1
    MessageBox MB_OK|MB_ICONSTOP "Run Setup again to repair the Installed apps entry, then retry uninstall." /SD IDOK
    Abort
  startup_failed:
    System::Call 'kernel32::CloseHandle(p R0)'
    SetErrorLevel 1
    MessageBox MB_OK|MB_ICONSTOP "Uninstall couldn't remove the Tifs sign-in entry. Check your Windows startup permissions and try again." /SD IDOK
    Abort
  uninstall_failed:
    System::Call 'kernel32::CloseHandle(p R0)'
    SetErrorLevel 1
    MessageBox MB_OK|MB_ICONSTOP "Uninstall couldn't finish. Close any program using the Tifs files and try again." /SD IDOK
    Abort
  done:
SectionEnd
