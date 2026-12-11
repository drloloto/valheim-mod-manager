; "Install" or "Portable" in one setup file. Hooks into Tauri's own NSIS template (bundle > windows > nsis >
; installerHooks), so the template itself stays upstream's.
;
; Portable puts the executable and the `portable` marker (src/lib.rs, portable_root) into a folder of the
; user's choice and stops there: no registry, no shortcuts, no uninstaller. Running the setup again on the
; same folder updates it; the `data` folder next to the executable is never touched.
;
;   setup.exe /PORTABLE                 the choice preselected
;   setup.exe /S /PORTABLE /D=C:\Games\VMM   without any window (/D must be last and unquoted)

!include nsDialogs.nsh
!include LogicLib.nsh

Var VmmPortable      ; 1 when "Portable" is chosen
Var VmmDir           ; the portable folder
Var VmmRadioPortable
Var VmmDirInput
Var VmmBrowse

; Before every page of the template.
Page custom VmmChoicePage VmmChoiceLeave

; The functions use variables and defines the template declares after this file is included. The template
; inserts this macro at top level further down, where all of them exist.
!macro NSIS_HOOK_PREFINISHPAGE
  Function VmmChoicePage
    ; The app's own updates run passive or with /UPDATE: never ask there.
    ${If} $PassiveMode = 1
    ${OrIf} $UpdateMode = 1
      Abort
    ${EndIf}
    ${If} $VmmDir == ""
      StrCpy $VmmDir "$EXEDIR\${PRODUCTNAME} Portable"
      ${GetOptions} $CMDLINE "/PORTABLE" $0
      ${IfNot} ${Errors}
        StrCpy $VmmPortable 1
      ${EndIf}
    ${EndIf}

    !insertmacro MUI_HEADER_TEXT "Install or portable" "Choose how to set up ${PRODUCTNAME}."
    nsDialogs::Create 1018
    Pop $0
    ${NSD_CreateRadioButton} 0 0 100% 12u "&Install (recommended)"
    Pop $1
    ${NSD_CreateLabel} 12u 13u -12u 20u "Start menu entry, automatic updates, uninstaller. Profiles and settings are kept in your Windows user profile."
    Pop $0
    ${NSD_CreateRadioButton} 0 40u 100% 12u "&Portable"
    Pop $VmmRadioPortable
    ${NSD_CreateLabel} 12u 53u -12u 28u "Everything stays in one folder: the app, profiles and settings. No shortcuts, no uninstaller. To update, run the new setup on the same folder."
    Pop $0
    ${NSD_CreateDirRequest} 12u 84u -80u 13u "$VmmDir"
    Pop $VmmDirInput
    ${NSD_CreateBrowseButton} -64u 83u 64u 15u "B&rowse..."
    Pop $VmmBrowse
    ${NSD_OnClick} $VmmBrowse VmmOnBrowse
    ${NSD_OnClick} $1 VmmOnChoice
    ${NSD_OnClick} $VmmRadioPortable VmmOnChoice
    ${If} $VmmPortable = 1
      ${NSD_Check} $VmmRadioPortable
    ${Else}
      ${NSD_Check} $1
    ${EndIf}
    Call VmmSyncInputs
    nsDialogs::Show
  FunctionEnd

  Function VmmOnChoice
    Pop $0
    Call VmmSyncInputs
  FunctionEnd

  Function VmmSyncInputs
    ${NSD_GetState} $VmmRadioPortable $0
    EnableWindow $VmmDirInput $0
    EnableWindow $VmmBrowse $0
  FunctionEnd

  Function VmmOnBrowse
    Pop $0
    nsDialogs::SelectFolderDialog "Folder for the portable version" "$EXEDIR"
    Pop $0
    ${If} $0 != error
      ${NSD_SetText} $VmmDirInput $0
    ${EndIf}
  FunctionEnd

  Function VmmChoiceLeave
    ${NSD_GetState} $VmmRadioPortable $VmmPortable
    ${If} $VmmPortable <> ${BST_CHECKED}
      StrCpy $VmmPortable 0
      Return
    ${EndIf}
    ${NSD_GetText} $VmmDirInput $VmmDir
    ${If} ${FileExists} "$VmmDir\uninstall.exe"
      MessageBox MB_ICONEXCLAMATION "This folder holds an installed program. Choose another folder for the portable version."
      Abort
    ${EndIf}
    ClearErrors
    CreateDirectory "$VmmDir"
    ${If} ${Errors}
      MessageBox MB_ICONEXCLAMATION "This folder cannot be created. Choose another one."
      Abort
    ${EndIf}
    StrCpy $INSTDIR $VmmDir
    ; Skips the template's remaining questions: previous installation, folder, start menu, finish.
    StrCpy $PassiveMode 1
  FunctionEnd
!macroend

; First thing in the template's install section; `Return` ends the section for a portable setup.
!macro NSIS_HOOK_PREINSTALL
  ${If} ${Silent}
    ${GetOptions} $CMDLINE "/PORTABLE" $0
    ${IfNot} ${Errors}
      StrCpy $VmmPortable 1
    ${EndIf}
  ${EndIf}
  ${If} $VmmPortable = 1
    ${If} ${FileExists} "$INSTDIR\uninstall.exe"
      SetErrorLevel 2
      Abort "This folder holds an installed program. Choose another folder for the portable version."
    ${EndIf}
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
    File "${MAINBINARYSRCPATH}"
    FileOpen $0 "$INSTDIR\portable" w
    FileClose $0
    ${IfNot} ${Silent}
      SetAutoClose true
      ExecShell "open" "$INSTDIR"
    ${EndIf}
    Return
  ${EndIf}
!macroend
