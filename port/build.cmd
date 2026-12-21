@echo off
call "%ProgramFiles(x86)%\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1 || exit /b 1
if not exist "%~dp0build" mkdir "%~dp0build"
cd /d "%~dp0build" || exit /b 1
cl /nologo /std:c++20 /O2 /MT /EHsc /W3 /DUNICODE /D_UNICODE /DNOMINMAX /DWIN32_LEAN_AND_MEAN /LD ..\dllmain.cpp ..\MfgKernels.cpp ..\Log.cpp ..\MfgPort\RuntimePayload.cpp /Fe:xemfg_port.dll /link bcrypt.lib || exit /b 1
