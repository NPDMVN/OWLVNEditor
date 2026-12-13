$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$rustDir = Join-Path $root "rust"
$jniOut = Join-Path $root "android\app\src\main\jniLibs"
$binOut = Join-Path $root "android\app\src\main\assets\bin"
New-Item -ItemType Directory -Force -Path $jniOut, $binOut | Out-Null

# Pick stable-gnullvm toolchain by default (supports all 4 Android targets and llvm-mingw host proc-macros)
$toolchain = if ($env:RUST_ANDROID_TOOLCHAIN) { $env:RUST_ANDROID_TOOLCHAIN } else { "+stable-x86_64-pc-windows-gnullvm" }

# Resolve Android NDK dynamically without hardcoding local user paths
$ndkHome = $env:ANDROID_NDK_HOME
if (-not $ndkHome -or -not (Test-Path $ndkHome)) {
    $sdkRoot = if ($env:ANDROID_HOME) {
        $env:ANDROID_HOME
    } elseif ($env:ANDROID_SDK_ROOT) {
        $env:ANDROID_SDK_ROOT
    } else {
        Join-Path $env:LOCALAPPDATA "Android\Sdk"
    }
    $ndkParent = Join-Path $sdkRoot "ndk"
    if (Test-Path $ndkParent) {
        $preferredNdk = Join-Path $ndkParent "26.3.11579264"
        if (Test-Path $preferredNdk) {
            $ndkHome = $preferredNdk
        } else {
            $latestNdk = Get-ChildItem $ndkParent -Directory | Sort-Object Name -Descending | Select-Object -First 1
            if ($latestNdk) { $ndkHome = $latestNdk.FullName }
        }
    }
}
if (-not $ndkHome -or -not (Test-Path $ndkHome)) {
    throw "Android NDK not found. Set ANDROID_NDK_HOME or ANDROID_HOME."
}

$ndkBin = Join-Path $ndkHome "toolchains\llvm\prebuilt\windows-x86_64\bin"
$llvmAr = Join-Path $ndkBin "llvm-ar.exe"
if (-not (Test-Path $llvmAr)) {
    throw "Android NDK llvm-ar not found at $llvmAr"
}

$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = Join-Path $ndkBin "aarch64-linux-android24-clang.cmd"
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_AR = $llvmAr
$env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER = Join-Path $ndkBin "armv7a-linux-androideabi24-clang.cmd"
$env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_AR = $llvmAr
$env:CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER = Join-Path $ndkBin "x86_64-linux-android24-clang.cmd"
$env:CARGO_TARGET_X86_64_LINUX_ANDROID_AR = $llvmAr
$env:CARGO_TARGET_I686_LINUX_ANDROID_LINKER = Join-Path $ndkBin "i686-linux-android24-clang.cmd"
$env:CARGO_TARGET_I686_LINUX_ANDROID_AR = $llvmAr

$targets = @(
    @{ Triple = "aarch64-linux-android";   Abi = "arm64-v8a";   Helper = "owledit-helper-aarch64" },
    @{ Triple = "armv7-linux-androideabi"; Abi = "armeabi-v7a"; Helper = "owledit-helper-armv7"   },
    @{ Triple = "x86_64-linux-android";    Abi = "x86_64";      Helper = "owledit-helper-x86_64"  },
    @{ Triple = "i686-linux-android";      Abi = "x86";         Helper = "owledit-helper-x86"     }
)

Push-Location $rustDir
try {
    foreach ($t in $targets) {
        Write-Host "=== Building $($t.Triple) ($($t.Abi)) ===" -ForegroundColor Cyan
        & cargo $toolchain build --release --target $t.Triple -p owledit-ffi -p owledit-helper
        if ($LASTEXITCODE -ne 0) {
            throw "Cargo build failed for $($t.Triple)"
        }

        $abiDir = Join-Path $jniOut $t.Abi
        New-Item -ItemType Directory -Force -Path $abiDir | Out-Null

        $soSrc = Join-Path $rustDir "target\$($t.Triple)\release\libowledit_core.so"
        $soDst = Join-Path $abiDir "libowledit_core.so"
        Copy-Item -Force $soSrc $soDst

        $helperSrc = Join-Path $rustDir "target\$($t.Triple)\release\owledit-helper"
        $helperDst = Join-Path $binOut $t.Helper
        Copy-Item -Force $helperSrc $helperDst

        Write-Host "  -> $soDst ($([math]::Round((Get-Item $soDst).Length / 1KB, 1)) KB)" -ForegroundColor Green
        Write-Host "  -> $helperDst ($([math]::Round((Get-Item $helperDst).Length / 1KB, 1)) KB)" -ForegroundColor Green
    }
} finally {
    Pop-Location
}

Write-Host "`nAll 4 Android ABIs built successfully!" -ForegroundColor Green
