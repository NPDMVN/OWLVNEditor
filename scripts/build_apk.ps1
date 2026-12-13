param(
    [switch]$RebuildRust
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$AndroidDir = Join-Path $Root "android"
$OutputDir = Join-Path $Root "output"

$JdkHome = if ($env:JAVA_HOME -and (Test-Path $env:JAVA_HOME)) {
    $env:JAVA_HOME
} else {
    Join-Path $env:USERPROFILE ".dmedit-tools\jdk17\jdk-17.0.21.1+2"
}
$AndroidSdk = if ($env:ANDROID_HOME -and (Test-Path $env:ANDROID_HOME)) {
    $env:ANDROID_HOME
} elseif ($env:ANDROID_SDK_ROOT -and (Test-Path $env:ANDROID_SDK_ROOT)) {
    $env:ANDROID_SDK_ROOT
} else {
    Join-Path $env:LOCALAPPDATA "Android\Sdk"
}
$GradleBat = if ($env:GRADLE_BIN -and (Test-Path $env:GRADLE_BIN)) {
    $env:GRADLE_BIN
} else {
    Join-Path $env:USERPROFILE ".dmedit-tools\gradle\gradle-8.10.2\bin\gradle.bat"
}

if ($RebuildRust) {
    Write-Host "==> Rebuilding Rust JNI + Root Helper for 4 ABIs..." -ForegroundColor Cyan
    & (Join-Path $PSScriptRoot "build_rust_android.ps1")
}

if (-not (Test-Path $JdkHome)) {
    throw "JDK 17 not found at $JdkHome. Set JAVA_HOME."
}
if (-not (Test-Path $AndroidSdk)) {
    throw "Android SDK not found at $AndroidSdk. Set ANDROID_HOME."
}
if (-not (Test-Path $GradleBat)) {
    throw "Gradle binary not found at $GradleBat. Set GRADLE_BIN."
}

$env:JAVA_HOME = $JdkHome
$env:ANDROID_HOME = $AndroidSdk
$env:ANDROID_SDK_ROOT = $AndroidSdk
$env:PATH = "$JdkHome\bin;$env:PATH"

$BuildGradlePath = Join-Path $AndroidDir "app\build.gradle.kts"
$VersionMatch = Select-String -Path $BuildGradlePath -Pattern 'versionName\s*=\s*"([^"]+)"' | Select-Object -First 1
$VersionName = if ($VersionMatch) { $VersionMatch.Matches[0].Groups[1].Value } else { "1.4.0" }

Push-Location $AndroidDir
try {
    Write-Host "==> Building OWLVNEditor v$VersionName APK (Debug & Release)..." -ForegroundColor Cyan
    & $GradleBat assembleDebug assembleRelease --no-daemon --stacktrace
    if ($LASTEXITCODE -ne 0) {
        throw "Gradle build failed with exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null

$DebugApk = Join-Path $AndroidDir "app\build\outputs\apk\debug\app-debug.apk"
$ReleaseApk = Join-Path $AndroidDir "app\build\outputs\apk\release\app-release.apk"

if (Test-Path $DebugApk) {
    Copy-Item -Force $DebugApk (Join-Path $OutputDir "OWLVNEditor-v$VersionName-debug.apk")
}
if (Test-Path $ReleaseApk) {
    Copy-Item -Force $ReleaseApk (Join-Path $OutputDir "OWLVNEditor-v$VersionName-release.apk")
}

Write-Host "==> Build complete! Output APKs:" -ForegroundColor Green
Get-ChildItem $OutputDir -Filter "*.apk" | ForEach-Object {
    $mb = [math]::Round($_.Length / 1MB, 2)
    Write-Host ("  - {0} ({1} MB)" -f $_.FullName, $mb)
}
