; Per-user Digifold installer (no admin). Used when NSIS is on PATH.
!define PRODUCT "Digifold"
!define VER "0.1.0"
Name "${PRODUCT}"
OutFile "..\..\dist\digifold-${VER}-win64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Digifold"
RequestExecutionLevel user
SetCompressor /SOLID lzma
Icon "..\..\assets\digifold.ico"
UninstallIcon "..\..\assets\digifold.ico"

Page directory
Page instfiles

Section "Install"
  SetOutPath "$INSTDIR"
  File "..\..\dist\payload\digifold-gui.exe"
  File /nonfatal "..\..\dist\payload\digifold.exe"
  File "..\..\assets\digifold.ico"
  File "..\..\LICENSE"
  CreateShortCut "$SMPROGRAMS\Digifold.lnk" "$INSTDIR\digifold-gui.exe" "" "$INSTDIR\digifold.ico"
  CreateShortCut "$DESKTOP\Digifold.lnk" "$INSTDIR\digifold-gui.exe" "" "$INSTDIR\digifold.ico"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Digifold" "DisplayName" "Digifold"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Digifold" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Digifold" "DisplayIcon" "$INSTDIR\digifold.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Digifold" "Publisher" "Digifold"
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\Digifold.lnk"
  Delete "$DESKTOP\Digifold.lnk"
  Delete "$INSTDIR\digifold-gui.exe"
  Delete "$INSTDIR\digifold.exe"
  Delete "$INSTDIR\digifold.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Digifold"
SectionEnd
