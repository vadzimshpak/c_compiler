cargo test

cargo run -p compiler -- main.c main.s
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

nasm -f win64 main.s -o main.obj
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cl /nologo main.obj /Fe:test.exe /link /SUBSYSTEM:CONSOLE libcmt.lib libvcruntime.lib libucrt.lib
exit $LASTEXITCODE
