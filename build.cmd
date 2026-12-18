@echo off
rem Builds the one program (launcher and engine) into dist\bin, ready to copy over the package.
cd /d "%~dp0"
cargo build --release -p vixo || exit /b 1
if not exist dist\bin\shader-replace mkdir dist\bin\shader-replace
copy /y target\release\vixo.exe dist\bin\VIXO.exe >nul || exit /b 1
copy /y target\shader-replace\* dist\bin\shader-replace\ >nul || exit /b 1
echo Done: dist\bin\VIXO.exe
