; What the generated NSIS installer does on top of its own work (`installerHooks` in tauri.conf.json):
; it puts our uninstaller beside the app and gives it to Windows, and gives projects their own icon.
; setup/build.ps1 builds that uninstaller first and puts it beside this file. Without it (`tauri build`
; by hand) NSIS's own stays.

!ifndef REMOVER_EXE
  !define REMOVER_EXE "${__FILEDIR__}\uninstall.exe"
!endif
!define REMOVER "TCursorUninstall.exe"

; The same extension and class as `fileAssociations` in tauri.conf.json.
!ifndef PROJECT_EXT
  !define PROJECT_EXT "tcursor"
!endif
!define PROJECT_CLASS "${PRODUCTNAME} Project"
!include "${__FILEDIR__}\project-icon.nsh"
!define PROJECT_ICON_FROM "${__FILEDIR__}\project.ico"

; Explorer keeps the pictures of icons until it is told that they changed. The desktop and the Start
; menu shortcut are named one by one, because their path and the path of the app stay the same.
!macro TELL_EXPLORER
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)' ; SHCNE_ASSOCCHANGED, SHCNF_FLUSH
  !insertmacro TELL_ABOUT "$DESKTOP\${PRODUCTNAME}.lnk"
  !insertmacro TELL_ABOUT "$SMPROGRAMS\${PRODUCTNAME}.lnk"
!macroend

!macro TELL_ABOUT shortcut
  ${If} ${FileExists} "${shortcut}"
    System::Call 'shell32::SHChangeNotify(i 0x2000, i 0x1005, w "${shortcut}", p 0)' ; SHCNE_UPDATEITEM, SHCNF_PATHW
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  SetOutPath $INSTDIR
  Delete "$INSTDIR\project-*.ico"
  File "/oname=${PROJECT_ICON}" "${PROJECT_ICON_FROM}"
  WriteRegStr SHCTX "Software\Classes\${PROJECT_CLASS}\DefaultIcon" "" "$INSTDIR\${PROJECT_ICON},0"
  !if /FileExists "${REMOVER_EXE}"
    File "/oname=${REMOVER}" "${REMOVER_EXE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "UninstallString" "$\"$INSTDIR\${REMOVER}$\""
    WriteRegStr SHCTX "${UNINSTKEY}" "QuietUninstallString" "$\"$INSTDIR\uninstall.exe$\" /S"
  !else
    !warning "No ${REMOVER_EXE}: the plain uninstaller is used."
  !endif
  !insertmacro TELL_EXPLORER
!macroend

; Before the files go, so that the folder is empty when NSIS wants to remove it.
!macro NSIS_HOOK_PREUNINSTALL
  Delete "$INSTDIR\${REMOVER}"
  Delete "$INSTDIR\project-*.ico"
  ${If} $UpdateMode <> 1
    ; The app keeps the pictures of its backgrounds here.
    Delete "$LOCALAPPDATA\${PRODUCTNAME}\bg_thumbs.json"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    ; NSIS gives the extension back to whoever had it before, and after an update that was TCursor.
    ReadRegStr $0 SHCTX "Software\Classes\.${PROJECT_EXT}" ""
    ${If} $0 == "${PROJECT_CLASS}"
    ${OrIf} $0 == ""
      DeleteRegValue SHCTX "Software\Classes\.${PROJECT_EXT}" ""
      DeleteRegValue SHCTX "Software\Classes\.${PROJECT_EXT}" "${PROJECT_CLASS}_backup"
      DeleteRegKey /ifempty SHCTX "Software\Classes\.${PROJECT_EXT}"
    ${EndIf}
  ${EndIf}
  !insertmacro TELL_EXPLORER
!macroend
