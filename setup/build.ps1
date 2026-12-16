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
    rustc --edition 2021 --crate-type cdylib setup/glass_module.rs -O -C strip=symbols "--remap-path-prefix=$PWD=." "--remap-path-prefix=$env:USERPROFILE=home" -o target/package/YozakuraGlass.dll
    if($LASTEXITCODE){throw 'Glass module build failed'}
    cargo build --release --locked --offline --features external-glass --bin yozakura
    if($LASTEXITCODE){throw 'Build failed'}
    rustc --edition 2021 setup/portable_glass.rs -O -C strip=symbols "--remap-path-prefix=$PWD=." "--remap-path-prefix=$env:USERPROFILE=home" -o target/package/Yozakura-Glass-Portable.exe
    if($LASTEXITCODE){throw 'Portable manager build failed'}
    $probe=New-Item -ItemType Directory -Path ("target/package/check-"+[guid]::NewGuid().ToString("N"))
    $app=Join-Path $probe.FullName 'Yozakura.exe'
    $dll=Join-Path $probe.FullName 'YozakuraGlass.dll'
    Copy-Item target/release/yozakura.exe $app
    foreach($case in @('missing','invalid','valid')){
        if($case -eq 'invalid'){[IO.File]::WriteAllText($dll,'invalid module')}
        if($case -eq 'valid'){Copy-Item target/package/YozakuraGlass.dll $dll -Force}
        $code=(Start-Process -FilePath $app -ArgumentList '--verify-renderer' -WindowStyle Hidden -PassThru -Wait).ExitCode
        if($code -ne [int]($case -ne 'valid')){throw "Renderer check failed ($case, exit $code)"}
    }
    Remove-Item -LiteralPath $dll,$app
    Remove-Item -LiteralPath $probe.FullName
    & "$WixBin\candle.exe" -nologo -arch x64 -out target\package\Product.wixobj setup\Product.wxs
    if($LASTEXITCODE){throw 'WiX compile failed'}
    & "$WixBin\light.exe" -nologo -spdb -out $env:YOZA_MSI target\package\Product.wixobj
    if($LASTEXITCODE){throw 'WiX link failed'}
    cargo build --release --locked --offline --features installer --bin setup
    if($LASTEXITCODE){throw 'Installer build failed'}
    Copy-Item target\release\setup.exe target\package\Yozakura-Setup-2.0.1.exe -Force
}finally{
    $env:YOZA_ICON,$env:YOZA_MSI,$env:CARGO_ENCODED_RUSTFLAGS=$prior
    Pop-Location
}
