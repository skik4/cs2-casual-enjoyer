; Installer hooks of Casual Enjoyer 1.0. Tauri's NSIS template includes this file
; (app/tauri.conf.json, bundle > windows > nsis > installerHooks) and inserts the macros
; below into its installer and uninstaller. The rules are 07 P5, P10 and P11;
; docs/migration.md has the facts behind the removal of 0.9. The file is UTF-8 for its
; Russian texts, as Tauri runs makensis with -INPUTCHARSET UTF8.

; 0.9.x was installed by electron-builder, which names the uninstall entry, and a key of
; its own beside it, after a UUID derived from the app id "cs2casualenjoyer" (version 5,
; in electron-builder's namespace 50e065bc-3134-11e6-9bab-38c9862bdaf3). The name is the
; same on every machine and in every 0.9.x, the first one installed with NSIS being 0.9.0.
; An install for this user has the entry in HKCU, one for all users in HKLM.
!define CE_LEGACY_ID "8d588333-c735-583e-b5c9-6890b2ab610e"
!define CE_LEGACY_UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${CE_LEGACY_ID}"
!define CE_LEGACY_INSTALL_KEY "Software\${CE_LEGACY_ID}"

; The text between the first two double quotes of a string, or nothing. Uses $R5 to $R7.
!macro CE_InQuotes out string
  StrCpy $R5 "${string}"
  StrCpy ${out} ""
  StrCpy $R6 0
  ${Do}
    StrCpy $R7 $R5 1 $R6
    ${If} $R7 == ""
    ${OrIf} $R7 == '"'
      ${ExitDo}
    ${EndIf}
    IntOp $R6 $R6 + 1
  ${Loop}
  ${If} $R7 == '"'
    IntOp $R6 $R6 + 1
    StrCpy $R5 $R5 "" $R6
    StrCpy $R6 0
    ${Do}
      StrCpy $R7 $R5 1 $R6
      ${If} $R7 == ""
      ${OrIf} $R7 == '"'
        ${ExitDo}
      ${EndIf}
      IntOp $R6 $R6 + 1
    ${Loop}
    ${If} $R7 == '"'
      StrCpy ${out} $R5 $R6
    ${EndIf}
  ${EndIf}
!macroend

; Removes the 0.9 whose entry is under `root` through its own uninstaller, run the way
; electron-builder's installers run an old version's (installUtil.nsh,
; uninstallOldVersion): a copy outside 0.9's folder, so that the folder goes whole, and
; `_?=` last, so that the process started here is the one doing the work and its end
; means the work is done.
;   /S                         no pages and no questions: the user was asked here
;   /currentuser or /allusers  the install the entry belongs to; the one for all users
;                              runs with administrator rights, which Windows asks for
;   --updated                  the data folder %APPDATA%\cs2-casual-enjoyer stays,
;                              whatever the build would do by default, and 0.9's files
;                              go all at once or not at all
; The GSI cfg in CS2's folder is never 0.9's uninstaller's to delete. $R4 becomes 1 when
; the entry is gone afterwards, whatever the uninstaller's exit code, else 0. Uses $R0 to
; $R7.
!macro CE_RemoveLegacy root mode
  StrCpy $R4 0
  ReadRegStr $R0 ${root} "${CE_LEGACY_UNINSTALL_KEY}" "UninstallString"
  ; The program between the quotes: "<folder>\Uninstall Casual-Enjoyer.exe" /currentuser
  !insertmacro CE_InQuotes $R1 $R0
  ${If} $R1 != ""
    ReadRegStr $R2 ${root} "${CE_LEGACY_INSTALL_KEY}" "InstallLocation"
    ${If} $R2 == ""
      ${GetParent} $R1 $R2
    ${EndIf}
    InitPluginsDir
    ClearErrors
    CopyFiles /SILENT /FILESONLY "$R1" "$PLUGINSDIR\legacy-uninstall.exe"
    ${IfNot} ${Errors}
      !if "${mode}" == "currentuser"
        ExecWait '"$PLUGINSDIR\legacy-uninstall.exe" /S /currentuser --updated _?=$R2' $R3
      !else
        ExecShellWait "runas" "$PLUGINSDIR\legacy-uninstall.exe" "/S /allusers --updated _?=$R2"
      !endif
      Delete "$PLUGINSDIR\legacy-uninstall.exe"
    ${EndIf}
  ${EndIf}
  ClearErrors
  ReadRegStr $R0 ${root} "${CE_LEGACY_UNINSTALL_KEY}" "UninstallString"
  ${If} $R0 == ""
    StrCpy $R4 1
  ${EndIf}
!macroend

; 07 P10, decided by the owner on 2026-11-08. When 0.9 is installed, for this user, for
; all users or both, the installer asks first, before any file of 1.0 goes in:
; - Yes removes 0.9 through its own uninstaller, and the install goes on;
; - No stops the install, and so does a removal that left 0.9 in place, with a message.
; So 1.0 is never installed beside 0.9. The question shows in a silent install too, as
; 0.9's updater runs one: NSIS shows a MessageBox without /SD whatever the mode.
;
; 0.9's uninstaller closes every running Casual-Enjoyer.exe of the user, a name Windows
; does not tell from 1.0's casual-enjoyer.exe, and deletes 0.9's shortcuts "Casual
; Enjoyer", on the desktop and in the Start menu where 1.0 puts its own. Here 1.0 neither
; runs nor has made its shortcuts yet.
!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $8 HKCU "${CE_LEGACY_UNINSTALL_KEY}" "UninstallString"
  ReadRegStr $9 HKLM "${CE_LEGACY_UNINSTALL_KEY}" "UninstallString"
  ${If} $8 != ""
  ${OrIf} $9 != ""
    ${If} $LANGUAGE == 1049
      StrCpy $6 "На компьютере установлена Casual Enjoyer 0.9. Удалить её сейчас?$\r$\n$\r$\nДанные 0.9 в 1.0 не переносятся: ключ и список друзей вводятся заново. Пока 0.9 установлена, 1.0 не установится."
      ${If} $9 != ""
        StrCpy $6 "$6$\r$\n$\r$\n0.9 установлена для всех пользователей, поэтому Windows попросит права администратора."
      ${EndIf}
    ${Else}
      StrCpy $6 "Casual Enjoyer 0.9 is installed on this computer. Remove it now?$\r$\n$\r$\n0.9's data does not carry over to 1.0: the key and the friends list are entered again. 1.0 will not install while 0.9 is installed."
      ${If} $9 != ""
        StrCpy $6 "$6$\r$\n$\r$\n0.9 is installed for all users, so Windows will ask for administrator rights."
      ${EndIf}
    ${EndIf}
    ${IfNot} ${Cmd} `MessageBox MB_YESNO|MB_ICONQUESTION|MB_TOPMOST|MB_SETFOREGROUND "$6" IDYES`
      Abort
    ${EndIf}

    StrCpy $7 1
    ${If} $8 != ""
      !insertmacro CE_RemoveLegacy HKCU currentuser
      ${If} $R4 = 0
        StrCpy $7 0
      ${EndIf}
    ${EndIf}
    ${If} $9 != ""
      !insertmacro CE_RemoveLegacy HKLM allusers
      ${If} $R4 = 0
        StrCpy $7 0
      ${EndIf}
    ${EndIf}
    ${If} $7 = 0
      ${If} $LANGUAGE == 1049
        StrCpy $6 "Casual Enjoyer 0.9 не удалилась, поэтому 1.0 не установлена.$\r$\n$\r$\nЗакройте 0.9 и запустите установку снова или удалите 0.9 в Параметрах Windows, в разделе «Приложения»."
      ${Else}
        StrCpy $6 "Casual Enjoyer 0.9 was not removed, so 1.0 is not installed.$\r$\n$\r$\nClose 0.9 and run this setup again, or remove 0.9 in Windows Settings, under Apps."
      ${EndIf}
      MessageBox MB_OK|MB_ICONEXCLAMATION|MB_TOPMOST|MB_SETFOREGROUND "$6"
      Abort
    ${EndIf}
  ${EndIf}
  ; A value not there leaves the error flag set; the template's own steps come next
  ClearErrors
!macroend

; 07 P11. 0.9's updater runs this installer with "--updated /S --force-run" after the
; user's Yes, and with "--updated /S" when it installs at 0.9's quit (electron-updater,
; NsisUpdater.doInstall). Tauri's installer starts the app after a silent install only for
; /R, so after a Yes nothing would come back: 1.0 starts here, as 0.9 did after each Yes
; (U8), and not after a quit (U9).
!macro NSIS_HOOK_POSTINSTALL
  ${If} ${Silent}
    ClearErrors
    ${GetOptions} $CMDLINE "--force-run" $R0
    ${IfNot} ${Errors}
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
    ${EndIf}
  ${EndIf}
!macroend

; 07 P5 and P13, decided by the owner on 2026-11-08. 1.0 keeps everything in one folder,
; %LOCALAPPDATA%\Casual Enjoyer (data_dir.rs): the program, "data" and "webview". Tauri's
; uninstaller removes only its own files, and the folder when it is empty. So, unless this
; is an update:
; - "webview" goes, a cache of the window's page;
; - with "Delete app data" ticked, "data" goes too, the settings with the sealed token and
;   key, the journal and the pool, and so does 0.9's old folder, which 1.0 never reads
;   (07 P13, 2026-12-15). Unticked, the data stays for the next install;
; - then the app's folder goes if nothing is left in it.
; The GSI cfg in CS2's folder stays either way, as 0.9's uninstaller left it.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    SetShellVarContext current
    RmDir /r "$LOCALAPPDATA\Casual Enjoyer\webview"
    ${If} $DeleteAppDataCheckboxState = 1
      RmDir /r "$LOCALAPPDATA\Casual Enjoyer\data"
      RmDir /r "$APPDATA\cs2-casual-enjoyer"
    ${EndIf}
    RmDir "$LOCALAPPDATA\Casual Enjoyer"
  ${EndIf}
!macroend
