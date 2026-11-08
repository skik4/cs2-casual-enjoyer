; Installer hooks of Casual Enjoyer 1.0. Tauri's NSIS template includes this file
; (app/tauri.conf.json, bundle > windows > nsis > installerHooks) and inserts the macros
; below into its installer and uninstaller. The rules are 07 P5, P10 and P11;
; docs/migration.md has the facts behind the removal of 0.9. Plain ASCII on purpose.

; 0.9.x was installed by electron-builder, which names the uninstall entry, and a key of
; its own beside it, after a UUID derived from the app id "cs2casualenjoyer" (version 5,
; in electron-builder's namespace 50e065bc-3134-11e6-9bab-38c9862bdaf3). The name is the
; same on every machine and in every 0.9.x, the first one installed with NSIS being 0.9.0.
!define CE_LEGACY_ID "8d588333-c735-583e-b5c9-6890b2ab610e"
!define CE_LEGACY_UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${CE_LEGACY_ID}"
!define CE_LEGACY_INSTALL_KEY "Software\${CE_LEGACY_ID}"
; The program of every 0.9.x
!define CE_LEGACY_EXE "Casual-Enjoyer.exe"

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

; Deletes a shortcut that starts the given program, as Tauri's own uninstaller deletes its.
!macro CE_DeleteShortcutTo shortcut target
  !insertmacro IsShortcutTarget "${shortcut}" "${target}"
  Pop $R6
  ${If} $R6 = 1
    !insertmacro UnpinShortcut "${shortcut}"
    Delete "${shortcut}"
  ${EndIf}
!macroend

; 07 P10. An install of 1.0 over 0.9 removes 0.9 first, through 0.9's own uninstaller, run
; the way electron-builder's installers run an old version's (installUtil.nsh,
; uninstallOldVersion): a copy outside 0.9's folder, so that the folder goes whole, and
; `_?=` last, so that the uninstaller does its work in the process started here and its
; exit means it is done.
;   /S            no pages and no questions
;   /currentuser  the per-user install the entry in HKCU belongs to; an install for all
;                 users has its entry in HKLM, needs administrator rights, and stays
;   --updated     the data folder %APPDATA%\cs2-casual-enjoyer stays, whatever the build
;                 would do by default, and 0.9's files go all at once or not at all
; The GSI cfg in CS2's folder is never 0.9's uninstaller's to delete.
;
; 0.9's uninstaller closes every running Casual-Enjoyer.exe of the user, a name Windows
; does not tell from 1.0's casual-enjoyer.exe, and deletes the shortcuts "Casual Enjoyer"
; on the desktop and in the Start menu, where 1.0 puts its own. On a first install 1.0
; neither runs nor has shortcuts yet. When an earlier install of 1.0 left 0.9 in place,
; 1.0's shortcuts are kept, and those that still start 0.9 are deleted here instead; a
; 1.0 still running then would be closed right after by the installer's own check anyway.
;
; When the uninstaller fails, 0.9 stays as it was, and the next install of 1.0, an update
; included, tries again.
!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R0 HKCU "${CE_LEGACY_UNINSTALL_KEY}" "UninstallString"
  ; The program between the quotes: "<folder>\Uninstall Casual-Enjoyer.exe" /currentuser
  !insertmacro CE_InQuotes $R1 $R0
  ${If} $R1 != ""
    ReadRegStr $R2 HKCU "${CE_LEGACY_INSTALL_KEY}" "InstallLocation"
    ${If} $R2 == ""
      ${GetParent} $R1 $R2
    ${EndIf}

    StrCpy $R3 ""
    !insertmacro IsShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $R6
    ${If} $R6 = 1
      StrCpy $R3 " --keep-shortcuts"
    ${EndIf}
    !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $R6
    ${If} $R6 = 1
      StrCpy $R3 " --keep-shortcuts"
    ${EndIf}

    InitPluginsDir
    ClearErrors
    CopyFiles /SILENT /FILESONLY "$R1" "$PLUGINSDIR\legacy-uninstall.exe"
    ${IfNot} ${Errors}
      ExecWait '"$PLUGINSDIR\legacy-uninstall.exe" /S /currentuser --updated$R3 _?=$R2' $R4
      ; A program that could not start leaves the exit code undefined
      ${If} ${Errors}
        StrCpy $R4 1
      ${EndIf}
      Delete "$PLUGINSDIR\legacy-uninstall.exe"
      ${If} $R4 = 0
      ${AndIf} $R3 != ""
        !insertmacro CE_DeleteShortcutTo "$DESKTOP\${PRODUCTNAME}.lnk" "$R2\${CE_LEGACY_EXE}"
        !insertmacro CE_DeleteShortcutTo "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$R2\${CE_LEGACY_EXE}"
      ${EndIf}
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

; 07 P5, decided by the owner on 2026-11-08. Tauri's uninstaller offers "Delete app data",
; unticked, and with it deletes only the folders named after the identifier: the app's
; data is not there but in %APPDATA%\cs2-casual-enjoyer, 0.9's folder (data_dir.rs). So
; the box takes that folder too: the settings with the sealed token and key, the journal,
; the pool, and what 0.9 left there. Unticked, or in an update, everything stays. The GSI
; cfg in CS2's folder stays either way, as 0.9's uninstaller left it.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    RmDir /r "$APPDATA\cs2-casual-enjoyer"
  ${EndIf}
!macroend
