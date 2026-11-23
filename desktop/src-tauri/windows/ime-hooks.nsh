; Lekhok NSIS hooks: register/unregister the bundled TSF IME.
;
; The installer runs as the current user. install.ps1 copies the payload to
; %LOCALAPPDATA%\Lekhok\IME and self-elevates only for the machine-wide
; regsvr32 registration. A failed registration is reported but does not roll
; back the desktop app; the app is still usable without Bengali direct input.
;
; No secrets or user text are read or written here.

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Registering the Lekhok Bengali IME..."
  ExecWait 'powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "$INSTDIR\tsf-payload\install.ps1" -SourceDll "$INSTDIR\tsf-payload\lekhok_ime.dll"' $0
  IntCmp $0 0 lekhok_ime_install_done
  DetailPrint "TSF registration returned exit code $0."
  IfSilent lekhok_ime_install_done
  MessageBox MB_ICONEXCLAMATION|MB_OK "Lekhok is installed, but the Bengali IME could not be registered (exit code $0). Open Settings > Apps > Lekhok or run windows-ime\scripts\install.ps1 as administrator."
lekhok_ime_install_done:
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  IfFileExists "$INSTDIR\tsf-payload\uninstall.ps1" 0 lekhok_ime_uninstall_done
  DetailPrint "Unregistering the Lekhok Bengali IME..."
  ExecWait 'powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "$INSTDIR\tsf-payload\uninstall.ps1"' $0
  IntCmp $0 0 lekhok_ime_uninstall_done
  DetailPrint "TSF unregistration returned exit code $0."
  IfSilent lekhok_ime_uninstall_done
  MessageBox MB_ICONEXCLAMATION|MB_OK "The app was removed, but the Bengali IME may still be registered (exit code $0). Run windows-ime\scripts\uninstall.ps1 as administrator if the profile remains."
lekhok_ime_uninstall_done:
!macroend
