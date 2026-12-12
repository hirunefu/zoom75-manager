# Runs a command with the MSVC build tools on PATH. rustc does not find this PC's Visual Studio by itself.
# Usage: scripts\dev.ps1 cargo test
$vc = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -property installationPath
cmd /c "`"$vc\VC\Auxiliary\Build\vcvars64.bat`" >nul && set" | ForEach-Object {
    if ($_ -match '^([^=]+)=(.*)$') { Set-Item -LiteralPath "env:$($Matches[1])" -Value $Matches[2] }
}
# GPUI's build does not find the SDK's shader compiler by itself either.
if (-not $env:GPUI_FXC_PATH) { $env:GPUI_FXC_PATH = "${env:WindowsSdkVerBinPath}x64\fxc.exe" }
$cmd, $rest = $args
& $cmd @rest
exit $LASTEXITCODE
