# Build the portable Windows x64 download from a clean Git checkout.
#Requires -Version 7.3
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = Split-Path $PSScriptRoot
$target = Join-Path $root 'target/portable'
$bundle = Join-Path $target 'bundle'
$zip = Join-Path $target 'YM-Wrap-Windows-x64.zip'
$oldFlags = $env:RUSTFLAGS
Push-Location $root
try {
    $commit = git rev-parse HEAD
    if (git status --porcelain --untracked-files=normal) {
        throw 'Commit local changes before packaging so source.zip matches the build.'
    }
    $metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    $version = ($metadata.packages | Where-Object name -eq 'ytmr-ui').version
    if (-not $version) { throw 'Missing ytmr-ui version' }

    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    cargo build --workspace --release --locked --target-dir $target
    New-Item -ItemType Directory -Force -Path $bundle | Out-Null
    Copy-Item -LiteralPath "$target/release/ytmr.exe", "$target/release/ytmr-host.exe" -Destination $bundle
    Copy-Item -LiteralPath LICENSE -Destination "$bundle/LICENSE.txt"
    & "$PSScriptRoot/notices.ps1" -Folder $bundle

    # Include the tested configuration examples and the two README illustrations.
    git -c core.autocrlf=false archive --format=zip --output="$bundle/source.zip" $commit -- `
        Cargo.toml Cargo.lock README.md LICENSE crates docs packaging presets scripts themes widgets `
        site/assets/widgets/card.webp site/assets/widgets/vinyl.webp
    $readme = Get-Content -LiteralPath "$PSScriptRoot/portable-README.txt" -Raw -Encoding utf8
    $readme.Replace('@VERSION@', $version).Replace('@COMMIT@', $commit) |
        Set-Content -LiteralPath "$bundle/README.txt" -Encoding utf8BOM -NoNewline

    # Never include unrelated files left in a local build directory.
    $names = 'ytmr.exe', 'ytmr-host.exe', 'README.txt', 'source.zip', 'LICENSE.txt', 'THIRD-PARTY.txt', 'RUST-LIBRARY.html'
    $files = foreach ($name in $names) {
        $file = Get-Item -LiteralPath "$bundle/$name"
        if (!$file.Length) { throw "Empty file: $name" }
        $file.FullName
    }
    Compress-Archive -LiteralPath $files -DestinationPath $zip -Force
    Get-FileHash -LiteralPath $zip -Algorithm SHA256 | Format-List
} finally {
    $env:RUSTFLAGS = $oldFlags
    Pop-Location
}
