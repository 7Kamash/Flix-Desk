@echo off
rem Builds native\out\gb-volume.dll with Visual Studio's own compiler: a mod
rem of Windhawk's with our own layer below it (shim).
setlocal
set "vs=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%i in (`"%vs%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "vsdir=%%i"
call "%vsdir%\VC\Auxiliary\Build\vcvars64.bat" >nul 2>nul
set "obj=%TEMP%\gb-volume"
if not exist "%obj%" mkdir "%obj%"
cd /d "%~dp0mods"
cl /nologo /c /O1 /MT /Brepro /I..\minhook\include ..\minhook\src\buffer.c ..\minhook\src\hook.c ..\minhook\src\trampoline.c ..\minhook\src\hde\hde64.c /Fo"%obj%\\" || exit /b 1
cl /nologo /std:c++20 /O1 /MT /EHsc /W1 /utf-8 /LD /DUNICODE /D_UNICODE /DWH_MOD /DGB_SYMBOLS=L\"more-\" /DWH_MOD_ID=L\"taskbar-volume-control-per-app\" /DWH_MOD_VERSION=L\"1.2\" /DGB_NO_BEFORE_UNINIT /FIwindhawk_api.h /Brepro /d1trimfile:"%~dp0mods" /I..\shim /I..\minhook\include taskbar-volume-control-per-app.cpp ..\shim\shim.cpp "%obj%\buffer.obj" "%obj%\hook.obj" "%obj%\trampoline.obj" "%obj%\hde64.obj" /Fo"%obj%\\" /Fe"%~dp0out\gb-volume.dll" /link /Brepro /IMPLIB:"%obj%\gb-volume.lib" WindowsApp.lib ole32.lib oleaut32.lib user32.lib gdi32.lib advapi32.lib comctl32.lib hid.lib ntdll.lib
