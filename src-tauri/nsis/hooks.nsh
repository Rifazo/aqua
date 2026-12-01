; AQUA installer hooks.
; AQUA registers itself for Windows startup from inside the app (Settings > Start with Windows).
; The uninstaller must remove that registration so nothing is left behind.

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "AQUA"
!macroend
