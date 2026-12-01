param(
  [Parameter(Mandatory)][ValidateSet('police', 'dpp', 'prisons')][string]$App,
  [Parameter(Mandatory)][string]$SigningConfig
)
$ErrorActionPreference = 'Stop'
$config = Get-Content "apps/$App/src-tauri/tauri.conf.json" -Raw | ConvertFrom-Json
$signer = (Get-Content $SigningConfig -Raw | ConvertFrom-Json).bundle.windows.certificateThumbprint
if (-not $signer) { throw 'Expected publisher identity is missing.' }
# The signing PFX is imported into My by CI, which does not establish trust.
# Trust only the checked-in public publisher certificate, on this disposable runner.
$publisherPath = (Resolve-Path 'www/public/pleadli-code-signing.cer').Path
$publisher = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new($publisherPath)
if ($publisher.Thumbprint -ne $signer) { throw 'Published publisher certificate does not match the configured signing identity.' }
$expectedSha256 = '71F3E63A81908517989A94737FB101B5ADF4B63D1BB0515F659458BA05E6'
if ($publisher.GetCertHashString([System.Security.Cryptography.HashAlgorithmName]::SHA256) -ne $expectedSha256) { throw 'Published publisher certificate fingerprint has changed.' }
foreach ($store in @('Root', 'TrustedPublisher')) {
  $null = Import-Certificate -FilePath $publisherPath -CertStoreLocation "Cert:\CurrentUser\$store"
}

$previous = Get-Content 'previous-feed/latest.json' -Raw | ConvertFrom-Json
$previousUrl = $previous.platforms.'windows-x86_64-msi'.url
if (-not $previousUrl -or -not $previousUrl.StartsWith("https://github.com/phe-rus/pleadli-releases/releases/download/$App-v")) { throw 'Previous MSI URL is missing or unexpected.' }
$oldMsi = Join-Path $env:RUNNER_TEMP "$App-previous.msi"
Invoke-WebRequest -Uri $previousUrl -OutFile $oldMsi
$candidate = @(Get-ChildItem candidate -Filter '*.msi')
if ($candidate.Count -ne 1) { throw 'Expected exactly one candidate MSI.' }
$installDir = Join-Path $env:RUNNER_TEMP "pleadli-installed-$App"
$executable = Join-Path $installDir "$App.exe"
$profile = Join-Path $env:APPDATA $config.identifier

function Install-Msi($Installer, $Label) {
  $signature = Get-AuthenticodeSignature -LiteralPath $Installer
  $actualSigner = $signature.SignerCertificate.Thumbprint
  Write-Output "MSI $Label signature: $($signature.Status); signer: $actualSigner; expected: $signer; $($signature.StatusMessage)"
  if ($actualSigner -ne $signer -or $signature.Status -ne 'Valid') { throw "MSI $Label publisher signature is invalid or unexpected: $($signature.StatusMessage)" }
  $log = Join-Path $env:RUNNER_TEMP "$App-$Label-install.log"
  $process = Start-Process msiexec.exe -ArgumentList @('/i', "`"$Installer`"", '/qn', '/norestart', "INSTALLDIR=`"$installDir`"", '/L*v', "`"$log`"") -Wait -PassThru
  if ($process.ExitCode -notin @(0, 3010)) { throw "MSI $Label installation failed: $($process.ExitCode). Log: $log" }
}

function Test-Launch($ExpectedVersion) {
  if (-not (Test-Path $executable)) { throw 'Installed application executable is missing.' }
  $version = [version]((Get-Item $executable).VersionInfo.ProductVersion.Split('+')[0])
  if ("$($version.Major).$($version.Minor).$($version.Build)" -ne $ExpectedVersion) { throw 'Installed executable version is incorrect.' }
  $process = Start-Process -FilePath $executable -PassThru
  try {
    for ($attempt = 0; $attempt -lt 30; $attempt++) {
      Start-Sleep -Seconds 1
      $process.Refresh()
      if ($process.HasExited) { throw 'Application exited before its window opened.' }
      if ($process.MainWindowHandle -ne 0) { break }
    }
    if ($process.MainWindowHandle -eq 0) { throw 'No native application window appeared.' }
    Write-Output "Native window opened for $App $ExpectedVersion."
  } finally {
    $process.Refresh()
    if (-not $process.HasExited) {
      [void]$process.CloseMainWindow()
      if (-not $process.WaitForExit(10000)) { Stop-Process -Id $process.Id -Force; throw 'Application did not close normally.' }
    }
  }
}

Install-Msi $oldMsi 'previous'
Test-Launch $previous.version
if (-not (Test-Path $profile)) { throw 'Application profile was not created by first launch.' }
$markerPath = Join-Path $profile 'acceptance-upgrade-marker.txt'
$marker = [guid]::NewGuid().ToString()
Set-Content $markerPath $marker
Install-Msi ($candidate[0].FullName) 'candidate'
Test-Launch $config.version
if ((Get-Content $markerPath -Raw).Trim() -ne $marker) { throw 'Profile marker was lost during upgrade.' }
Write-Output 'MSI installation, native-window launch and profile-marker upgrade checks passed. Institutional data migration and NSIS execution require separate acceptance.'
