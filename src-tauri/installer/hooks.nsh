; The look and the words of the Windows installer. Tauri includes it before the pages.

; The colors of the app's dark theme.
!define MUI_BGCOLOR "070707"
!define MUI_TEXTCOLOR "EEEEEE"
!define MUI_INSTFILESPAGE_COLORS "EEEEEE 090909"
!define MUI_HEADERIMAGE_RIGHT
; Without it, the text of the check boxes stays black, on black.
!define MUI_FORCECLASSICCONTROLS

; By number, because the languages are loaded after this file: 1033 is English and 1034 Spanish.
LangString cyranoWelcomeTitle 1033 "Welcome to Cyrano"
LangString cyranoWelcomeTitle 1034 "Te damos la bienvenida"
LangString cyranoWelcomeText 1033 "Several coding agents at once, each on its own branch, with the models you choose.$\r$\n$\r$\nIt is installed only for you, so it needs no administrator. No account and no telemetry.$\r$\n$\r$\n$_CLICK"
LangString cyranoWelcomeText 1034 "Varios agentes de código a la vez, cada uno en su propia rama y con los modelos que elijas.$\r$\n$\r$\nSe instala solo para ti, así que no hace falta ser administrador. Sin cuenta y sin telemetría.$\r$\n$\r$\nPulsa Siguiente para continuar."
LangString cyranoFinishTitle 1033 "Cyrano is ready"
LangString cyranoFinishTitle 1034 "Cyrano está listo"
LangString cyranoFinishText 1033 "Add the key of a provider in Settings › Models, or start Ollama, and send your first agent."
LangString cyranoFinishText 1034 "Añade la clave de un proveedor en Ajustes › Modelos, o abre Ollama, y envía a tu primer agente."

!define MUI_WELCOMEPAGE_TITLE "$(cyranoWelcomeTitle)"
!define MUI_WELCOMEPAGE_TEXT "$(cyranoWelcomeText)"
!define MUI_FINISHPAGE_TITLE "$(cyranoFinishTitle)"
!define MUI_FINISHPAGE_TEXT "$(cyranoFinishText)"

; The plugin of this folder paints the windows like the app: its font, its buttons and its colors.
!addplugindir "${TAURIDIR}\..\target\installer\i686-pc-windows-msvc\release"
!define MUI_CUSTOMFUNCTION_GUIINIT cyranoStyle
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.cyranoStyle

; Not a page: it is only the place where a plugin can already be called.
!macro NSIS_HOOK_PREFINISHPAGE
  Function cyranoStyle
    cyrano_installer::style
  FunctionEnd
  Function un.cyranoStyle
    cyrano_installer::style
  FunctionEnd
!macroend
