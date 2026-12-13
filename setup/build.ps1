param([string]$WixBin = $env:WIXBIN)
$ErrorActionPreference='Stop'
if(!$WixBin){throw 'Pass -WixBin with the directory containing candle.exe and light.exe.'}
$WixBin=(Resolve-Path -LiteralPath $WixBin).Path
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    & .\work\compile.ps1
    & "$WixBin\candle.exe" -nologo -arch x64 -out bin\Product.wixobj setup\Product.wxs
    if($LASTEXITCODE){throw 'WiX compile failed'}
    & "$WixBin\light.exe" -nologo -spdb -out bin\Yozakura.msi bin\Product.wixobj
    if($LASTEXITCODE){throw 'MSI link failed'}
    & "$env:SystemRoot\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /platform:x64 /win32manifest:work\app.manifest /win32icon:work\Bloom.ico /resource:bin\Yozakura.msi,Yozakura.msi /codepage:65001 /optimize+ /out:bin\Yozakura-Setup.exe setup\Setup.cs
    if($LASTEXITCODE){throw 'Setup build failed'}
}finally{Pop-Location}

