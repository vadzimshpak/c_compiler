$ErrorActionPreference = 'Stop'

Push-Location -LiteralPath $PSScriptRoot
try {
    cargo build --release --locked -p compiler
    if ($LASTEXITCODE -ne 0) {
        throw "Сборка завершилась с ошибкой. Код выхода Cargo — $LASTEXITCODE."
    }

    $distDir = Join-Path $PSScriptRoot 'dist'
    $exePath = Join-Path $distDir 'compiler.exe'

    New-Item -ItemType Directory -Path $distDir -Force | Out-Null
    Copy-Item -LiteralPath '.\target\release\compiler.exe' -Destination $exePath -Force

    Write-Host "Готово — $exePath"
}
finally {
    Pop-Location
}