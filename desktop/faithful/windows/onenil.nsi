; [designed: T293] Per-user Windows x64 installer. Saves live outside this directory.
; The standard NSIS stub runs under WOW64. The game payload is x64.
Target x86-unicode
Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"

Name "One-Nil"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\One-Nil"
InstallDirRegKey HKCU "Software\One-Nil" "InstallDir"
RequestExecutionLevel user
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "One-Nil"
VIAddVersionKey "FileDescription" "One-Nil Windows installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "One-Nil contributors"

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\onenil-desktop.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "One-Nil requires 64-bit Windows on an x64 system."
    Abort
  ${EndIf}
FunctionEnd

Section "One-Nil"
  SetShellVarContext current
  SetRegView 64
  SetOutPath "$INSTDIR"
  File "${PAYLOAD}\onenil-desktop.exe"
  File "${PAYLOAD}\README.md"
  SetOutPath "$INSTDIR\share"
  File "${PAYLOAD}\share\PxPlus_IBM_VGA_8x16.ttf"
  File "${PAYLOAD}\share\FONT-LICENSE.TXT"
  SetOutPath "$INSTDIR\demo"
  File "${PAYLOAD}\demo\metadata.json"
  SetOutPath "$INSTDIR\engine\tests\fixtures\prepared_match"
  File "${PAYLOAD}\engine\tests\fixtures\prepared_match\admission.json"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\One-Nil.lnk" "$INSTDIR\onenil-desktop.exe"
  WriteRegStr HKCU "Software\One-Nil" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\One-Nil" "DisplayName" "One-Nil"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\One-Nil" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\One-Nil" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\One-Nil" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\One-Nil" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\One-Nil" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  SetRegView 64
  Delete "$SMPROGRAMS\One-Nil.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\One-Nil"
  DeleteRegKey HKCU "Software\One-Nil"
  Delete "$INSTDIR\engine\tests\fixtures\prepared_match\admission.json"
  RMDir "$INSTDIR\engine\tests\fixtures\prepared_match"
  RMDir "$INSTDIR\engine\tests\fixtures"
  RMDir "$INSTDIR\engine\tests"
  RMDir "$INSTDIR\engine"
  Delete "$INSTDIR\demo\metadata.json"
  RMDir "$INSTDIR\demo"
  Delete "$INSTDIR\share\FONT-LICENSE.TXT"
  Delete "$INSTDIR\share\PxPlus_IBM_VGA_8x16.ttf"
  RMDir "$INSTDIR\share"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\onenil-desktop.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
