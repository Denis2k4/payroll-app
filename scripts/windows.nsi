Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\HeheHRRust"
Name "HeheHR 3"
OutFile "${OUTPUT}\HeheHR-Rust-Setup-${VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\HeheHR-Rust"
SetCompressor /SOLID lzma
Icon "..\src-tauri\icons\icon.ico"
UninstallIcon "..\src-tauri\icons\icon.ico"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Vietnamese"
!insertmacro MUI_LANGUAGE "English"

Section "HeheHR"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${SOURCE}\HeheHR.exe"
  !ifdef LOADER
    File "${SOURCE}\WebView2Loader.dll"
  !endif
  CreateShortcut "$DESKTOP\HeheHR 3.lnk" "$INSTDIR\HeheHR.exe"
  CreateShortcut "$SMPROGRAMS\HeheHR 3.lnk" "$INSTDIR\HeheHR.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${APPKEY}" "DisplayName" "HeheHR 3"
  WriteRegStr HKCU "${APPKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\HeheHR.exe"
  WriteRegStr HKCU "${APPKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$DESKTOP\HeheHR 3.lnk"
  Delete "$SMPROGRAMS\HeheHR 3.lnk"
  Delete "$INSTDIR\HeheHR.exe"
  !ifdef LOADER
    Delete "$INSTDIR\WebView2Loader.dll"
  !endif
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${APPKEY}"
SectionEnd
