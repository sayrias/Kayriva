Unicode True

!ifndef APP_VERSION
  !define APP_VERSION "2.0.0-beta.1"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "Kayriva-Setup.exe"
!endif
!ifndef STAGE_DIR
  !define STAGE_DIR "."
!endif

!include "MUI2.nsh"

Name "Kayriva ${APP_VERSION}"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\Kayriva"
InstallDirRegKey HKCU "Software\Kayriva" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_ICON "${STAGE_DIR}\kayriva.ico"
!define MUI_UNICON "${STAGE_DIR}\kayriva.ico"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES

!define MUI_FINISHPAGE_RUN "$INSTDIR\Kayriva.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Kayriva"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Turkish"

Var StartMenuFolder

Section "Kayriva (required)" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${STAGE_DIR}\Kayriva.exe"
  File "${STAGE_DIR}\kayriva-remote-agent.exe"
  File "${STAGE_DIR}\kayriva.ico"

  SetOutPath "$INSTDIR\models"
  File "${STAGE_DIR}\models\catalog.json"

  SetOutPath "$INSTDIR\extensions"
  File "${STAGE_DIR}\extensions\catalog.json"

  SetOutPath "$INSTDIR\extensions\skills"
  File "${STAGE_DIR}\extensions\skills\catalog.json"

  SetOutPath "$INSTDIR\colab"
  File "${STAGE_DIR}\colab\Kayriva_Remote_GPU_Server.ipynb"

  WriteRegStr HKCU "Software\Kayriva" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kayriva" "DisplayName" "Kayriva"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kayriva" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kayriva" "Publisher" "Kayriva"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kayriva" "DisplayIcon" "$INSTDIR\kayriva.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kayriva" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kayriva" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kayriva" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kayriva" "NoRepair" 1

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  StrCpy $StartMenuFolder "$SMPROGRAMS\Kayriva"
  CreateDirectory "$StartMenuFolder"
  CreateShortcut "$StartMenuFolder\Kayriva.lnk" "$INSTDIR\Kayriva.exe" "" "$INSTDIR\kayriva.ico" 0
  CreateShortcut "$StartMenuFolder\Uninstall Kayriva.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\kayriva.ico" 0
SectionEnd

Section "Desktop shortcut" SecDesktop
  CreateShortcut "$DESKTOP\Kayriva.lnk" "$INSTDIR\Kayriva.exe" "" "$INSTDIR\kayriva.ico" 0
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\Kayriva.lnk"
  Delete "$SMPROGRAMS\Kayriva\Kayriva.lnk"
  Delete "$SMPROGRAMS\Kayriva\Uninstall Kayriva.lnk"
  RMDir "$SMPROGRAMS\Kayriva"

  Delete "$INSTDIR\Kayriva.exe"
  Delete "$INSTDIR\kayriva-remote-agent.exe"
  Delete "$INSTDIR\kayriva.ico"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$INSTDIR\models\catalog.json"
  RMDir "$INSTDIR\models"
  Delete "$INSTDIR\extensions\skills\catalog.json"
  RMDir "$INSTDIR\extensions\skills"
  Delete "$INSTDIR\extensions\catalog.json"
  RMDir "$INSTDIR\extensions"
  Delete "$INSTDIR\colab\Kayriva_Remote_GPU_Server.ipynb"
  RMDir "$INSTDIR\colab"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kayriva"
  DeleteRegKey HKCU "Software\Kayriva"
SectionEnd
