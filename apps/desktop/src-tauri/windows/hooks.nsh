; MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
!define MUI_WELCOMEPAGE_TITLE "$(MultiHearWelcomeTitle)"
!define MUI_WELCOMEPAGE_TEXT "$(MultiHearWelcomeText)"
!define MUI_UNICON "${TAURIDIR}\icons\icon.ico"

!macro NSIS_HOOK_PREFINISHPAGE
  !define MUI_FINISHPAGE_TITLE "$(MultiHearFinishTitle)"
  !define MUI_FINISHPAGE_TEXT "$(MultiHearFinishText)"
!macroend

!macro NSIS_HOOK_PREINSTALL
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    InitPluginsDir
    File "/oname=$PLUGINSDIR\receiver-maintenance.exe" "${MAINBINARYSRCPATH}"
    !insertmacro MultiHearStopReceiver "$PLUGINSDIR\receiver-maintenance.exe"
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro MultiHearStopReceiver "$INSTDIR\${MAINBINARYNAME}.exe"
  ${EndIf}
  ${If} $UpdateMode <> 1
    ReadRegStr $MultiHearPreservedRun HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MultiHear"
    ${If} $MultiHearPreservedRun == '"$INSTDIR\${MAINBINARYNAME}.exe" --agent'
    ${OrIf} $MultiHearPreservedRun == '"$INSTDIR\${MAINBINARYNAME}.exe" --startup'
      StrCpy $MultiHearPreservedRun ""
    ${EndIf}
    ${If} $DeleteAppDataCheckboxState = 1
      StrCpy $MultiHearCleanProfile 1
      ; Validate the actual profile paths with the complete removal helper.
      StrCpy $DeleteAppDataCheckboxState 0
    ${EndIf}
  ${EndIf}
!macroend
Var MultiHearPreservedRun
Var MultiHearCleanProfile

!macro MultiHearStopReceiver helper
  ClearErrors
  ExecWait '"${helper}" --stop-installed-agent "$INSTDIR\${MAINBINARYNAME}.exe"' $0
  ${If} ${Errors}
  ${OrIf} $0 != 0
    SetErrorLevel 1
    Abort "$(MultiHearStopFailed)"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MultiHear"
  ${If} $0 == '"$INSTDIR\${MAINBINARYNAME}.exe" --agent'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MultiHear" '"$INSTDIR\${MAINBINARYNAME}.exe" --startup'
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Tauri removes the product-named Run value during a normal uninstall.
  ${If} $MultiHearPreservedRun != ""
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MultiHear" "$MultiHearPreservedRun"
  ${EndIf}
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "${MANUPRODUCTKEY}" ""
    DeleteRegValue HKCU "${MANUPRODUCTKEY}" "Installer Language"
    DeleteRegKey /ifempty HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"
    ${If} $MultiHearCleanProfile = 1
      InitPluginsDir
      File "/oname=$PLUGINSDIR\profile-maintenance.exe" "${MAINBINARYSRCPATH}"
      ClearErrors
      ExecWait '"$PLUGINSDIR\profile-maintenance.exe" --complete-cleanup' $0
      ${If} ${Errors}
      ${OrIf} $0 != 0
        SetErrorLevel 3
        Abort "$(MultiHearCleanupFailed)"
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend
