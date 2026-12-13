@echo off
rem Builds the native executable. usage: build.cmd [Release^|RelWithDebInfo^|Debug] [jobs]
setlocal
set "ROOT=%~dp0"
set "CONFIG=%~1"
if not defined CONFIG set "CONFIG=Release"
set "JOBS=%~2"
if not defined JOBS set "JOBS=6"
if not exist "%ROOT%game\default.xex" (
  echo game\default.xex not found. Run: python tools\extract_iso.py "path\to\game.iso"
  exit /b 1
)
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%I in (`"%VSWHERE%" -latest -products * -property installationPath`) do set "VSROOT=%%I"
if not defined VSROOT (echo Visual Studio Build Tools not found.& exit /b 1)
call "%VSROOT%\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64 >nul || exit /b 1
for /d %%D in ("%ROOT%.tools\llvm\clang+llvm-*") do set "PATH=%%~fD\bin;%PATH%"
set "PATH=%PATH%;%VSROOT%\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin;%VSROOT%\Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja"
set "SDK=%ROOT%.tools\rexglue-sdk\win-amd64"
cd /d "%ROOT%"
cmake --preset win-amd64 -DCMAKE_PREFIX_PATH="%SDK:\=/%" || exit /b 1
cmake --build out/build/win-amd64 --config %CONFIG% --parallel %JOBS%
