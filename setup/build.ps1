param([string]$WixBin = $env:WIXBIN)
$ErrorActionPreference='Stop'
if(!$WixBin){throw 'Set WIXBIN to the WiX 3.14 bin directory.'}
$WixBin=(Resolve-Path -LiteralPath $WixBin).Path
$rc=(Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\*\x64\rc.exe' | Sort-Object FullName | Select-Object -Last 1).FullName
if(!$rc){throw 'Install the Windows SDK.'}
Push-Location (Split-Path $PSScriptRoot -Parent)
$prior=@($env:YOZA_ICON,$env:YOZA_MSI,$env:CARGO_ENCODED_RUSTFLAGS)
try {
    New-Item -ItemType Directory -Force target\package | Out-Null
    $env:YOZA_ICON="$PWD\target\package\brand.res"
    $env:YOZA_MSI="$PWD\target\package\Yozakura.msi"
    $env:CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$PWD=." + [char]31 + "--remap-path-prefix=$env:USERPROFILE=home"
    & $rc /nologo "/fo$env:YOZA_ICON" setup\brand.rc
    if($LASTEXITCODE){throw 'Resource compilation failed'}
    cargo build --release --locked --offline --bin yozakura
    if($LASTEXITCODE){throw 'Build failed'}
    & "$WixBin\candle.exe" -nologo -arch x64 -out target\package\Product.wixobj setup\Product.wxs
    if($LASTEXITCODE){throw 'WiX compile failed'}
    & "$WixBin\light.exe" -nologo -spdb -out $env:YOZA_MSI target\package\Product.wixobj
    if($LASTEXITCODE){throw 'WiX link failed'}
    cargo build --release --locked --offline --features installer --bin setup
    if($LASTEXITCODE){throw 'Installer build failed'}
    Copy-Item target\release\setup.exe target\package\Yozakura-Setup-2.0.0.exe -Force
}finally{
    $env:YOZA_ICON,$env:YOZA_MSI,$env:CARGO_ENCODED_RUSTFLAGS=$prior
    Pop-Location
}
