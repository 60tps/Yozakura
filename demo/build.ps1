$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    New-Item -ItemType Directory -Force bin | Out-Null
    $assets=foreach($key in 'Desktop','Controls','Center','Island','Colors','Locations'){"/resource:demo\$key.png,$key.png"}
    & "$env:SystemRoot\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /codepage:65001 /optimize+ /win32manifest:work\app.manifest /win32icon:work\Bloom.ico /out:bin\Yozakura-Demo.exe @assets demo\Preview.cs
    if($LASTEXITCODE){throw "Demo compilation failed"}
}finally{Pop-Location}

