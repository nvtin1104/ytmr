<#
Builds Youtube MWrap and puts it into an MSIX package under target\msix.

  build.ps1                      ytmr.msix, unsigned
  build.ps1 -Thumbprint <hash>   signed with a certificate from Cert:\CurrentUser\My,
                                 whose subject becomes the package's publisher;
                                 new-certificate.ps1 makes one
  build.ps1 -Register            also installs it for this user straight from the
                                 build folder (needs Developer Mode, no certificate)

Needs the Windows SDK. The version comes from Cargo.toml.
#>
param([string]$Thumbprint, [switch]$Register)
$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$out = Join-Path $root 'target\msix'
$layout = Join-Path $out 'layout'
$package = Join-Path $out 'ytmr.msix'

function Invoke-Tool {
    $tool, $arguments = $args
    $log = & $tool @arguments 2>&1
    if ($LASTEXITCODE) { throw "$tool failed:`n$($log -join "`n")" }
}

$kits = "${env:ProgramFiles(x86)}\Windows Kits\10\bin"
$sdk = Get-ChildItem "$kits\10.*\x64\makeappx.exe" -ErrorAction Ignore |
    Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $sdk) { throw 'The Windows SDK is not installed' }
$sdk = $sdk.DirectoryName

# Without the C runtime inside, a clean machine could not start the programs.
$before = $env:RUSTFLAGS
$env:RUSTFLAGS = '-C target-feature=+crt-static'
try {
    cargo build --release --manifest-path "$root\Cargo.toml" --target-dir "$out\cargo"
    if ($LASTEXITCODE) { throw 'cargo build failed' }
} finally { $env:RUSTFLAGS = $before }

if (Test-Path $layout) {
    # An installed development copy runs from this very folder.
    $running = Get-Process ytmr, ytmr-host -ErrorAction Ignore | Where-Object Path -like "$layout\*"
    if ($running) { throw 'Youtube MWrap is running from the build folder; quit it from the tray first' }
    Remove-Item $layout -Recurse -Force
}
New-Item -ItemType Directory $layout, "$layout\Public" | Out-Null
Copy-Item "$out\cargo\release\ytmr.exe", "$out\cargo\release\ytmr-host.exe" $layout
Copy-Item "$root\LICENSE" "$layout\LICENSE.txt"
& "$PSScriptRoot\notices.ps1" -Folder $layout
Copy-Item "$PSScriptRoot\Images", "$PSScriptRoot\Strings" $layout -Recurse
# Files in here are readable by other apps; the folder itself has to exist.
Copy-Item "$PSScriptRoot\Images\StoreLogo.png" "$layout\Public\logo.png"

$manifest = [xml]::new()
$manifest.Load("$PSScriptRoot\AppxManifest.xml")
$version = [regex]::Match((Get-Content "$root\Cargo.toml" -Raw), '(?m)^version = "(\d+\.\d+\.\d+)').Groups[1].Value
$manifest.Package.Identity.Version = "$version.0"
if ($Thumbprint) {
    $manifest.Package.Identity.Publisher = (Get-Item "Cert:\CurrentUser\My\$Thumbprint").Subject
}
$manifest.Save("$layout\AppxManifest.xml")

# The index that finds pictures by size and texts by language.
Invoke-Tool "$sdk\makepri.exe" createconfig /cf "$out\priconfig.xml" /dq en-US /o
# Splitting it up by scale is only for bundles.
$config = [xml]::new()
$config.Load("$out\priconfig.xml")
$split = $config.SelectSingleNode('//packaging')
if ($split) { [void]$split.ParentNode.RemoveChild($split) }
$config.Save("$out\priconfig.xml")
Invoke-Tool "$sdk\makepri.exe" new /pr $layout /cf "$out\priconfig.xml" /mn "$layout\AppxManifest.xml" /of "$layout\resources.pri" /o
# The index holds the texts themselves.
Remove-Item "$layout\Strings" -Recurse

Invoke-Tool "$sdk\makeappx.exe" pack /d $layout /p $package /o
if ($Thumbprint) {
    Invoke-Tool "$sdk\signtool.exe" sign /fd SHA256 /sha1 $Thumbprint $package
    # What other computers need to trust a self-signed package; holds no private key.
    Export-Certificate -Cert (Get-Item "Cert:\CurrentUser\My\$Thumbprint") -FilePath "$out\ytmr.cer" | Out-Null
}
"$package ($([math]::Round((Get-Item $package).Length / 1MB, 1)) MB)"

if ($Register) {
    Add-AppxPackage -Register "$layout\AppxManifest.xml" -ForceUpdateFromAnyVersion
    'Installed for this user'
}
