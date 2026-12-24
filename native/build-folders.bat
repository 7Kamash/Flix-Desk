@echo off
rem Builds native\out\gb-folders.dll with Visual Studio's own compiler: a mod
rem of Windhawk's with our own layer below it (shim). WINUI is a folder with the
rem C++/WinRT headers of WinUI 3 (winrt\Microsoft.UI.Xaml.h), made by cppwinrt.
rem The two exports have to be named here: XAML asks for them and Explorer ends
rem when they are missing, and this compiler leaves out what combaseapi.h knows.
setlocal
set "vs=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%i in (`"%vs%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "vsdir=%%i"
call "%vsdir%\VC\Auxiliary\Build\vcvars64.bat" >nul 2>nul
set "obj=%TEMP%\gb-folders"
if not exist "%obj%" mkdir "%obj%"
cd /d "%~dp0mods"
cl /nologo /c /O1 /MT /Brepro /I..\minhook\include ..\minhook\src\buffer.c ..\minhook\src\hook.c ..\minhook\src\trampoline.c ..\minhook\src\hde\hde64.c /Fo"%obj%\\" || exit /b 1
cl /nologo /std:c++latest /O1 /MT /EHsc /W1 /bigobj /utf-8 /Zc:preprocessor /LD /DUNICODE /D_UNICODE /DWINVER=0x0A00 /D_WIN32_WINNT=0x0A00 /DNOMINMAX /DWH_MOD /DGB_SYMBOLS=L\"more-\" /DWH_MOD_ID=L\"windows-11-file-explorer-styler\" /DWH_MOD_VERSION=L\"1.7.2\" /DGB_NO_BEFORE_UNINIT /DGB_LATE /FIwindhawk_api.h /Brepro /d1trimfile:"%WINUI%" /d1trimfile:"%~dp0mods" /I..\shim /I..\minhook\include /I"%WINUI%" windows-11-file-explorer-styler.cpp ..\shim\shim.cpp "%obj%\buffer.obj" "%obj%\hook.obj" "%obj%\trampoline.obj" "%obj%\hde64.obj" /Fo"%obj%\\" /Fe"%~dp0out\gb-folders.dll" /link /Brepro /EXPORT:DllGetClassObject,PRIVATE /EXPORT:DllCanUnloadNow,PRIVATE /IMPLIB:"%obj%\gb-folders.lib" WindowsApp.lib ole32.lib oleaut32.lib user32.lib gdi32.lib advapi32.lib comctl32.lib shell32.lib shlwapi.lib d2d1.lib dwmapi.lib msimg32.lib uxtheme.lib dxguid.lib
