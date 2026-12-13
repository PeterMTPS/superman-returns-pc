@echo off
rem Builds the native executable. usage: build.cmd [Release^|RelWithDebInfo^|Debug] [jobs]
setlocal
set "ROOT=%~dp0"
set "CONFIG=%~1"
if not defined CONFIG set "CONFIG=Release"
set "JOBS=%~2"
if not defined JOBS set "JOBS=6"
if not exist "%ROOT%game\default.xex" (
  echo game\default.xex not found. The launcher extracts it from the disc image: cd launcher, cargo run --release
  exit /b 1
)
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
for /f "usebackq delims=" %%I in (`"%VSWHERE%" -latest -products * -property installationPath`) do set "VSROOT=%%I"
if not defined VSROOT (echo Visual Studio Build Tools not found.& exit /b 1)
call "%VSROOT%\Common7\Tools\VsDevCmd.bat" -arch=x64 -host_arch=x64 >nul || exit /b 1
for /d %%D in ("%ROOT%.tools\llvm\clang+llvm-*") do set "PATH=%%~fD\bin;%PATH%"
set "PATH=%VSROOT%\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin;%VSROOT%\Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja;%PATH%"
set "SDK=%ROOT%.tools\rexglue-sdk\win-amd64"
cd /d "%ROOT%"
rem The launcher passes the Rust layer already compiled in SR_PORT_LIB. Without it, cargo builds it.
set "PORTLIB="
if defined SR_PORT_LIB set "PORTLIB=%SR_PORT_LIB:\=/%"
cmake --preset win-amd64 -DCMAKE_PREFIX_PATH="%SDK:\=/%" -DSR_PORT_LIB="%PORTLIB%" || exit /b 1
cmake --build out/build/win-amd64 --config %CONFIG% --parallel %JOBS%
