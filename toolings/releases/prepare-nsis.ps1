$ErrorActionPreference = 'Stop'

# Tauri CLI 2.11.4: crates/tauri-bundler/src/bundle/windows/nsis/mod.rs.
# Keep Tauri's checks enabled; prepare the same verified tools with retryable downloads.
function Get-VerifiedTool($Url, $Sha256, $Sha1, $Path) {
  for ($attempt = 1; $attempt -le 3; $attempt++) {
    try {
      Invoke-WebRequest -Uri $Url -OutFile $Path
      if ((Get-FileHash $Path -Algorithm SHA256).Hash -ne $Sha256 -or
          (Get-FileHash $Path -Algorithm SHA1).Hash -ne $Sha1) {
        throw 'Downloaded tool does not match its pinned checksums.'
      }
      return
    } catch {
      if ($attempt -eq 3) { throw }
      Write-Warning "Tool download attempt $attempt failed verification; retrying."
      Start-Sleep -Seconds 2
    }
  }
}

$archive = Join-Path $env:RUNNER_TEMP 'pleadli-nsis-3.11.zip'
Get-VerifiedTool 'https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.11/nsis-3.11.zip' 'c7d27f780ddb6cffb4730138cd1591e841f4b7edb155856901cdf5f214394fa1' 'EF7FF767E5CBD9EDD22ADD3A32C9B8F4500BB10D' $archive
$staging = Join-Path $env:RUNNER_TEMP 'pleadli-nsis-tools'
Expand-Archive -Path $archive -DestinationPath $staging -Force
$cache = Join-Path $env:LOCALAPPDATA 'tauri/NSIS'
New-Item -ItemType Directory -Path $cache -Force | Out-Null
Copy-Item -Path (Join-Path $staging 'nsis-3.11/*') -Destination $cache -Recurse -Force
$plugins = Join-Path $cache 'Plugins/x86-unicode/additional'
New-Item -ItemType Directory -Path $plugins -Force | Out-Null
Get-VerifiedTool 'https://github.com/tauri-apps/nsis-tauri-utils/releases/download/nsis_tauri_utils-v0.5.3/nsis_tauri_utils.dll' '5ba143b5db4a87d32d6e7802e033330aae56cbceabe0d1e3ba41948385ad4709' '75197FEE3C6A814FE035788D1C34EAD39349B860' (Join-Path $plugins 'nsis_tauri_utils.dll')
Write-Output 'Prepared NSIS tools with verified SHA-256 and Tauri SHA-1 checksums.'
