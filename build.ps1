param(
    [Parameter(Position = 0)]
    [string]$KeystorePath
)

$ErrorActionPreference = "Stop"

try {
    $keystore = $null
    if (-not [string]::IsNullOrWhiteSpace($KeystorePath)) {
        $keystore = (Resolve-Path -LiteralPath $KeystorePath -ErrorAction Stop).Path
        if (-not (Test-Path -LiteralPath $keystore -PathType Leaf)) {
            throw "Keystore path is not a file: $KeystorePath"
        }
    }

    if ($env:JAVA_HOME -and -not (Test-Path (Join-Path $env:JAVA_HOME "bin\java.exe"))) {
        $java = Get-Command java.exe -ErrorAction SilentlyContinue
        if ($java) {
            $env:JAVA_HOME = Split-Path (Split-Path $java.Source -Parent) -Parent
            Write-Host "Using Java from PATH: $env:JAVA_HOME"
        }
        else {
            throw "JAVA_HOME is invalid and java.exe is not available on PATH."
        }
    }

    $sdk = if ($env:ANDROID_SDK_ROOT) {
        $env:ANDROID_SDK_ROOT
    }
    elseif ($env:ANDROID_HOME) {
        $env:ANDROID_HOME
    }
    else {
        Join-Path $env:LOCALAPPDATA "Android\Sdk"
    }
    if (-not (Test-Path -LiteralPath $sdk -PathType Container)) {
        throw "Android SDK not found. Set ANDROID_SDK_ROOT or ANDROID_HOME."
    }

    if ($keystore) {
        $apksigner = Get-ChildItem (Join-Path $sdk "build-tools") -Directory -ErrorAction Stop |
            Sort-Object { [version]$_.Name } -Descending |
            ForEach-Object {
                $candidate = Join-Path $_.FullName "apksigner.bat"
                if (Test-Path -LiteralPath $candidate -PathType Leaf) {
                    $candidate
                }
            } |
            Select-Object -First 1
        if (-not $apksigner) {
            throw "apksigner.bat not found under $sdk\build-tools. Install Android SDK Build-Tools."
        }
    }

    $root = $PSScriptRoot
    Push-Location $root
    try {
        & dx build --platform android --target aarch64-linux-android --release
        if ($LASTEXITCODE -ne 0) {
            throw "dx build failed with exit code $LASTEXITCODE."
        }

        $androidProject = Join-Path $root "target\dx\jj-lib\release\android\app"
        $gradleWrapper = Join-Path $androidProject "gradlew.bat"
        if (-not (Test-Path -LiteralPath $gradleWrapper -PathType Leaf)) {
            throw "Generated Gradle wrapper not found: $gradleWrapper"
        }

        Push-Location $androidProject
        try {
            & $gradleWrapper assembleRelease
            if ($LASTEXITCODE -ne 0) {
                throw "Gradle assembleRelease failed with exit code $LASTEXITCODE."
            }
        }
        finally {
            Pop-Location
        }

        $outputDir = Join-Path $androidProject "app\build\outputs\apk\release"
        $unsignedApk = Join-Path $outputDir "app-release-unsigned.apk"
        $signedApk = Join-Path $outputDir "app-release.apk"
        if (-not (Test-Path -LiteralPath $unsignedApk -PathType Leaf)) {
            throw "Gradle did not produce the expected APK: $unsignedApk"
        }

        if ($keystore) {
            $alias = Read-Host "Key alias (leave blank if the keystore contains only one key)"
            $signArgs = @("sign", "--ks", $keystore)
            if (-not [string]::IsNullOrWhiteSpace($alias)) {
                $signArgs += @("--ks-key-alias", $alias.Trim())
            }
            $signArgs += @("--out", $signedApk, $unsignedApk)
            & $apksigner @signArgs
            if ($LASTEXITCODE -ne 0) {
                throw "APK signing failed with exit code $LASTEXITCODE."
            }

            & $apksigner verify --verbose $signedApk
            if ($LASTEXITCODE -ne 0) {
                throw "APK signature verification failed with exit code $LASTEXITCODE."
            }

            Write-Host "Signed release APK: $signedApk"
        }
        else {
            Write-Warning "No keystore supplied; this release APK is unsigned and cannot be installed or distributed as-is."
            Write-Host "Unsigned release APK: $unsignedApk"
        }
    }
    finally {
        Pop-Location
    }
}
catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
}
