@echo off
rem Builds native\out\gb-logo.dll with Visual Studio's own compiler. The other
rem modules need llvm-mingw, see build.sh.
setlocal
set "vs=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%i in (`"%vs%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "vsdir=%%i"
call "%vsdir%\VC\Auxiliary\Build\vcvars64.bat" >nul 2>nul
set "obj=%TEMP%\gb-logo"
if not exist "%obj%" mkdir "%obj%"
cd /d "%~dp0mods"
cl /nologo /std:c++20 /O1 /MT /EHsc /W3 /LD /DUNICODE /D_UNICODE /Brepro /d1trimfile:"%~dp0mods" /I..\minhook\include logo.cpp ..\minhook\src\buffer.c ..\minhook\src\hook.c ..\minhook\src\trampoline.c ..\minhook\src\hde\hde64.c /Fo"%obj%\\" /Fe"%~dp0out\gb-logo.dll" /link /Brepro /DEF:logo.def /IMPLIB:"%obj%\gb-logo.lib" WindowsApp.lib ole32.lib user32.lib
