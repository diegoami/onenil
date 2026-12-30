# [designed: T293] Build the locked native Windows target and stage only release assets.
param(
    [Parameter(Mandatory)] [ValidatePattern('^\d+\.\d+\.\d+$')] [string] $Version,
    [Parameter(Mandatory)] [string] $OutputDirectory
)
$ErrorActionPreference = 'Stop'

function Invoke-Checked([string] $Command, [string[]] $Arguments) {
    & $Command @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Command exited with $LASTEXITCODE" }
}

$repo = Split-Path -Parent $PSScriptRoot
$output = (New-Item -ItemType Directory -Force -Path $OutputDirectory).FullName
$nsis = Get-Command makensis.exe -ErrorAction SilentlyContinue
$compiler = if ($nsis) { $nsis.Source } else { Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe' }
if (-not (Test-Path -LiteralPath $compiler -PathType Leaf)) { throw 'Install NSIS 3 and add makensis.exe to PATH.' }

$work = Join-Path ([System.IO.Path]::GetTempPath()) ('onenil-package-' + [guid]::NewGuid().ToString('N'))
$payload = Join-Path $work 'payload'
$target = if ($env:CARGO_TARGET_DIR) {
    $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($env:CARGO_TARGET_DIR)
} else { Join-Path $repo 'desktop\faithful\target' }
$installerName = "One-Nil-$Version-windows-x64-setup.exe"
$stagedInstaller = Join-Path $work $installerName
$rustFlags = $env:RUSTFLAGS
try {
    $env:RUSTFLAGS = "$rustFlags -C target-feature=+crt-static".Trim()
    Invoke-Checked cargo @('build', '--manifest-path', (Join-Path $repo 'desktop\faithful\Cargo.toml'),
        '--locked', '--release', '--features', 'software', '--bin', 'onenil-desktop',
        '--target', 'x86_64-pc-windows-msvc', '--target-dir', $target)

    New-Item -ItemType Directory -Force -Path $payload, "$payload\share", "$payload\demo",
        "$payload\engine\tests\fixtures\prepared_match" | Out-Null
    Copy-Item -LiteralPath "$target\x86_64-pc-windows-msvc\release\onenil-desktop.exe" -Destination $payload
    Copy-Item -LiteralPath "$repo\desktop\faithful\windows\README.md" -Destination $payload
    Copy-Item -LiteralPath "$repo\docs\desktop-fidelity\mockups\FONT-LICENSE.TXT" -Destination "$payload\share"
    Invoke-Checked python @("$repo\desktop\faithful\fetch_font.py", '--path', "$payload\share\PxPlus_IBM_VGA_8x16.ttf")
    Copy-Item -LiteralPath "$repo\demo\metadata.json" -Destination "$payload\demo"
    Copy-Item -LiteralPath "$repo\engine\tests\fixtures\prepared_match\admission.json" `
        -Destination "$payload\engine\tests\fixtures\prepared_match"

    Invoke-Checked $compiler @('/WX', "/DVERSION=$Version", "/DPAYLOAD=$payload", "/DOUTPUT=$stagedInstaller",
        "$repo\desktop\faithful\windows\onenil.nsi")
    $hash = (Get-FileHash -LiteralPath $stagedInstaller -Algorithm SHA256).Hash.ToLowerInvariant()
    Move-Item -LiteralPath $stagedInstaller -Destination (Join-Path $output $installerName) -Force
    [System.IO.File]::WriteAllText((Join-Path $output 'SHA256SUMS'), "$hash  $installerName`n")
} finally {
    $env:RUSTFLAGS = $rustFlags
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}
