<#
Collects the license texts of everything that is linked into Youtube MWrap.

  notices.ps1 -Folder <folder>   writes THIRD-PARTY.txt and RUST-LIBRARY.html there

The texts come from the crates themselves. The few that are published without one
take it from licenses\<start of the crate's name>.txt. A crate with neither is an error.
#>
param([Parameter(Mandatory)][string]$Folder)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new()

$root = Split-Path $PSScriptRoot
$target = 'x86_64-pc-windows-msvc'
$common = '--manifest-path', "$root\Cargo.toml", '--locked'

$packages = @{}
$metadata = cargo metadata @common --format-version 1 --filter-platform $target
if ($LASTEXITCODE) { throw 'cargo metadata failed' }
foreach ($package in ($metadata | ConvertFrom-Json -AsHashtable).packages) {
    $packages["$($package.name) v$($package.version)"] = $package
}

# Tools that only run during the build are not part of the programs.
$linked = cargo tree @common --workspace -e 'normal,no-proc-macro' --target $target --prefix none --format '{p}'
if ($LASTEXITCODE) { throw 'cargo tree failed' }
$names = $linked | ForEach-Object { ($_ -split ' ')[0..1] -join ' ' } |
    Where-Object { $_.Trim() } | Sort-Object -Unique

$own = Get-ChildItem "$PSScriptRoot\licenses\*.txt"
$rows = [Collections.Generic.List[string]]::new()
$users = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal) # text -> the crates it belongs to
$missing = foreach ($name in $names) {
    $package = $packages[$name]
    if (-not $package) { throw "cargo metadata does not know $name" }
    if (-not $package.source) { continue } # our own
    $rows.Add("$name`n    $($package.license)`n    $($package.repository)")

    # Slint is used under the GPL, the same text as our own license.
    if ($package.license -like 'GPL-3.0-only OR LicenseRef-Slint*') { continue }

    $source = Split-Path $package.manifest_path
    $files = @(Get-ChildItem $source -Recurse -File | Where-Object {
            ($_.Name -match '^(licen[cs]e|copying|copyright|notice|unlicense)' -or $_.Directory.Name -eq 'LICENSES') -and
            $_.Extension -notin '.rs', '.html' -and $_.FullName -notmatch '\\tests?\\'
        } | Sort-Object FullName)
    if (-not $files) { $files = @($own | Where-Object { $package.name.StartsWith($_.BaseName) }) }
    if (-not $files) { $name; continue }
    foreach ($file in $files) {
        $text = ((Get-Content $file -Raw) -replace "`r`n", "`n").Trim("`n", ' ', [char]0xFEFF)
        if (-not $users.Contains($text)) { $users[$text] = [Collections.Generic.List[string]]::new() }
        if (-not $users[$text].Contains($name)) { $users[$text].Add($name) }
    }
}
if ($missing) { throw "No license text for: $($missing -join ', '). Add it to packaging\licenses." }

$line = '=' * 78
$parts = @(
    "Youtube MWrap contains the software listed here. Its own license is in LICENSE.txt,`n" +
    "which is also the license Slint is used under. The notices of the Rust standard`n" +
    'library are in RUST-LIBRARY.html.'
    $rows -join "`n"
    foreach ($text in $users.Keys) { "$line`n$($users[$text] -join "`n")`n$line`n`n$text" }
)
Set-Content "$Folder\THIRD-PARTY.txt" (($parts -join "`n`n") -replace "`n", "`r`n") -Encoding utf8BOM

$library = Join-Path (rustc --print sysroot) 'share\doc\rust\COPYRIGHT-library.html'
if (-not (Test-Path $library)) { throw "The Rust toolchain has no $library" }
Copy-Item $library "$Folder\RUST-LIBRARY.html"

"$($rows.Count) libraries, $($users.Count) license texts"
