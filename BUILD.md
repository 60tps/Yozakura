# Building Yozakura

Use Windows 11 x64 and Windows PowerShell. Extract the source archive first. Open PowerShell in the folder containing README.md. The build scripts use the .NET Framework 4.8 compiler, Windows metadata and the framework assemblies on the build machine.

## Desktop app and demo

    .\work\compile.ps1
    .\demo\build.ps1

The portable app is `bin\Yozakura.exe`. The demo viewer is `bin\Yozakura-Demo.exe`. The viewer embeds only the six sample PNG files, the icon and the manifest. It does not need the desktop app to run.

## Installer

The packaging script uses [WiX Toolset 3.14.1](https://github.com/wixtoolset/wix3/releases/tag/wix3141rtm). Download the binaries archive separately and extract it. Pass the folder containing candle.exe and light.exe. Adjust this example to match your machine.

    .\setup\build.ps1 -WixBin 'C:\Tools\WiX314'

This recompiles the app, creates a per-user Windows Installer package and embeds it in `bin\Yozakura-Setup.exe`. WiX may report ICE91 because the install location belongs to the current account. The package does not offer a machine-wide install.

The setup window passes the locale and selected panels to the MSI. The panel flags are 1 for Start and Search, 2 for Quick Settings and the mixer, 4 for clipboard history and 8 for notifications. Zero leaves integration off initially. The tray option can enable all panels in that case.

## Checks before publishing

Run the following from the project root. Both checks exit without installing the app.

    $demo = Start-Process .\bin\Yozakura-Demo.exe -ArgumentList '--check' -Wait -PassThru
    $setup = Start-Process .\bin\Yozakura-Setup.exe -ArgumentList '--check' -Wait -PassThru
    $demo.ExitCode
    $setup.ExitCode

Both exit codes should be zero. These checks cover resource loading and setup defaults. Test a real install and uninstall in a separate Windows account before distributing a new release. Check sign-in behavior, shortcuts, panel selection and removal from Installed apps.

For a new MSI release, change the product version and product ID in `setup/Product.wxs`. Update the matching product ID in `setup/Setup.cs` and keep the upgrade code stable.

Use the source archive for the repository. Attach the three EXEs and SHA256SUMS.txt to a GitHub release. The intermediate MSI, object files, local profiles and build logs stay out of the repository.
