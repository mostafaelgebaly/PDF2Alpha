Unicode true
ManifestDPIAware true
ManifestSupportedOS all
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 16
SetDatablockOptimize on
CRCCheck force
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "payload.nsh"
!define APPDIR "$LOCALAPPDATA\Programs\PDF2Alpha"
!define MENU "$SMPROGRAMS\PDF2Alpha"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\PDF2Alpha"
!define WV "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
Name "PDF2Alpha"
Caption "PDF2Alpha Setup"
BrandingText "PDF2Alpha   /   2.1"
InstallDir "${APPDIR}"
OutFile "..\..\PDF2Alpha-2.1-Setup-x64.exe"
VIProductVersion "2.1.0.0"
VIAddVersionKey "ProductName" "PDF2Alpha"
VIAddVersionKey "ProductVersion" "2.1.0"
VIAddVersionKey "FileDescription" "PDF2Alpha for Windows x64"
VIAddVersionKey "FileVersion" "2.1.0"
VIAddVersionKey "LegalCopyright" "PDF2Alpha contributors"
!define MUI_ICON "..\ui\app.ico"
!define MUI_UNICON "..\ui\app.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "header.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "header.bmp"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Welcome to PDF2Alpha"
!define MUI_WELCOMEPAGE_TEXT "Turn PDF pages into transparent PNGs. Choose a resolution, preview the result and export a whole batch.$\r$\n$\r$\nSetup adds the desktop app and command-line tools to your Windows account. You can choose whether to connect Codex.$\r$\n$\r$\nIf Microsoft WebView2 is missing, setup will download it from Microsoft."
!insertmacro MUI_PAGE_WELCOME
!define MUI_COMPONENTSPAGE_TEXT_TOP "Choose how you want to use PDF2Alpha. You can also connect Codex later from the Start menu."
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "PDF2Alpha is ready"
!define MUI_FINISHPAGE_TEXT "Open the app and choose Try a sample PDF to explore your first export.$\r$\n$\r$\nFind PDF2Alpha and the quick guide in your Start menu. If you connected Codex, restart it and start a new conversation."
!define MUI_FINISHPAGE_RUN "$INSTDIR\PDF2Alpha.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open PDF2Alpha"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\Quick start.html"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Read the quick guide"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  SetShellVarContext current
  StrCpy $INSTDIR "${APPDIR}"
  ${IfNot} ${AtLeastWin10}
  ${OrIfNot} ${RunningX64}
    MessageBox MB_ICONSTOP|MB_OK "PDF2Alpha requires 64-bit Windows 10 or later." /SD IDOK
    Abort
  ${EndIf}
  SetRegView 64
  ReadRegStr $0 HKCU "${ARP}" "InstallLocation"
  ${If} $0 != $INSTDIR
  ${AndIf} ${FileExists} "$INSTDIR\*.*"
    MessageBox MB_ICONSTOP|MB_OK "A different folder already exists at $INSTDIR. Move it to a safe place before installing." /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

Function un.onInit
  SetShellVarContext current
  SetRegView 64
  ReadRegStr $0 HKCU "${ARP}" "InstallLocation"
  ${If} $0 != $INSTDIR
  ${OrIf} $INSTDIR != "${APPDIR}"
    MessageBox MB_ICONSTOP|MB_OK "Run Uninstall from Windows Settings for the account that installed PDF2Alpha." /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

!macro checkFile file
  !define mark "check_${__LINE__}"
  ${mark}:
  ${If} ${FileExists} "$INSTDIR\${file}"
    ClearErrors
    FileOpen $1 "$INSTDIR\${file}" a
    ${If} ${Errors}
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Please close PDF2Alpha and any AI clients using it. Then choose Retry." /SD IDCANCEL IDRETRY ${mark}
      Abort
    ${EndIf}
    FileClose $1
  ${EndIf}
  !undef mark
!macroend

!macro unlocked
  !insertmacro checkFile "PDF2Alpha.exe"
  !insertmacro checkFile "engine\pdf2alpha.exe"
  !insertmacro checkFile "engine\pdf2alpha-mcp.exe"
  !insertmacro checkFile "engine\pdfium.dll"
!macroend

Function WebView
  SetRegView 32
  ReadRegStr $0 HKLM "${WV}" "pv"
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    ReadRegStr $0 HKCU "${WV}" "pv"
  ${EndIf}
  SetRegView 64
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    InitPluginsDir
    SetOutPath "$PLUGINSDIR"
    File "..\..\tools\MicrosoftEdgeWebview2Setup.exe"
    retry_runtime:
    DetailPrint "Downloading the Microsoft WebView2 Runtime..."
    ClearErrors
    ExecWait '"$PLUGINSDIR\MicrosoftEdgeWebview2Setup.exe" /silent /install' $1
    ${If} ${Errors}
    ${OrIf} $1 != 0
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "WebView2 could not be installed. Check your internet connection or install Microsoft Edge WebView2 Runtime, then run setup again." /SD IDCANCEL IDRETRY retry_runtime
      Abort
    ${EndIf}
  ${EndIf}
FunctionEnd

Section "PDF2Alpha desktop app and tools" Main
  SectionIn RO
  !insertmacro unlocked
  Call WebView
  !insertmacro InstallPayload
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "${MENU}"
  CreateShortcut "${MENU}\PDF2Alpha.lnk" "$INSTDIR\PDF2Alpha.exe"
  CreateShortcut "${MENU}\PDF2Alpha quick guide.lnk" "$INSTDIR\Quick start.html" "" "$INSTDIR\PDF2Alpha.exe" 0
  CreateShortcut "${MENU}\Connect PDF2Alpha to Codex.lnk" "$INSTDIR\engine\pdf2alpha-mcp.exe" "--connect-ui" "$INSTDIR\PDF2Alpha.exe" 0 SW_SHOWMINIMIZED
  CreateShortcut "${MENU}\Disconnect PDF2Alpha from Codex.lnk" "$INSTDIR\engine\pdf2alpha-mcp.exe" "--disconnect-ui" "$INSTDIR\PDF2Alpha.exe" 0 SW_SHOWMINIMIZED
  WriteRegStr HKCU "${ARP}" "DisplayName" "PDF2Alpha"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "2.1.0"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\PDF2Alpha.exe"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  WriteRegDWORD HKCU "${ARP}" "EstimatedSize" ${PAYLOAD_KB}
SectionEnd

Section /o "Create a desktop shortcut" Desktop
  ${IfNot} ${FileExists} "$DESKTOP\PDF2Alpha.lnk"
    CreateShortcut "$DESKTOP\PDF2Alpha.lnk" "$INSTDIR\PDF2Alpha.exe"
    WriteRegDWORD HKCU "${ARP}" "CreatedShortcut" 1
  ${EndIf}
SectionEnd

Section /o "Connect to Codex (MCP)" Codex
  DetailPrint "Connecting PDF2Alpha to Codex..."
  nsExec::ExecToStack '"$INSTDIR\engine\pdf2alpha-mcp.exe" --connect'
  Pop $0
  Pop $1
  ${If} $0 != "0"
    MessageBox MB_OK|MB_ICONEXCLAMATION "PDF2Alpha is installed. Codex could not be connected. Review your Codex settings, then use Connect PDF2Alpha to Codex in the Start menu.$\r$\n$\r$\n$1" /SD IDOK
  ${EndIf}
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${Main} "Includes the converter, sample PDF, command-line tools and a local MCP server. The desktop app works without an AI account."
  !insertmacro MUI_DESCRIPTION_TEXT ${Desktop} "Add a shortcut to your desktop."
  !insertmacro MUI_DESCRIPTION_TEXT ${Codex} "Adds a local tool to your Codex settings. Codex can open PDFs, export files and receive paths and page previews."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  !insertmacro unlocked
  ${If} ${FileExists} "$INSTDIR\engine\pdf2alpha-codex.linked"
  ${AndIf} ${FileExists} "$INSTDIR\engine\pdf2alpha-mcp.exe"
    nsExec::ExecToStack '"$INSTDIR\engine\pdf2alpha-mcp.exe" --disconnect'
    Pop $0
    Pop $1
    ${If} $0 != "0"
      MessageBox MB_OK|MB_ICONEXCLAMATION "Codex settings were left in place. Review the pdf2alpha entry in Codex if you edited or moved it." /SD IDOK
    ${EndIf}
  ${EndIf}
  ReadRegDWORD $0 HKCU "${ARP}" "CreatedShortcut"
  ${If} $0 == 1
    Delete "$DESKTOP\PDF2Alpha.lnk"
  ${EndIf}
  Delete "${MENU}\PDF2Alpha.lnk"
  Delete "${MENU}\PDF2Alpha quick guide.lnk"
  Delete "${MENU}\Connect PDF2Alpha to Codex.lnk"
  Delete "${MENU}\Disconnect PDF2Alpha from Codex.lnk"
  RMDir "${MENU}"
  !insertmacro RemovePayload
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${ARP}"
SectionEnd

