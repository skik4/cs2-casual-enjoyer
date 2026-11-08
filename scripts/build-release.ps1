# The release build (docs/release.md, 1 and 2). Asks for the update signing key's file and
# its password, runs `tauri build`, which builds and signs the setup, then writes and checks
# the release's files with scripts/release-files.mjs.
#
# The password is typed hidden and lives only in this process and the build it starts:
# nothing of it is printed or written to disk.
#
# Usage, at the repository's root:
#   pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\build-release.ps1
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

$key = Read-Host 'Path to the update signing key file, kept outside the repository'
$key = $key.Trim('"', ' ')
if (-not (Test-Path -LiteralPath $key -PathType Leaf)) {
  throw 'No key file at that path.'
}
$password = Read-Host -AsSecureString 'Key password'

$env:TAURI_SIGNING_PRIVATE_KEY = $key
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringUni(
  [Runtime.InteropServices.Marshal]::SecureStringToBSTR($password))
try {
  npm run tauri build
  if ($LASTEXITCODE -ne 0) { throw "tauri build ended with code $LASTEXITCODE." }
} finally {
  Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY, Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue
}

node scripts/release-files.mjs
if ($LASTEXITCODE -ne 0) { throw 'The release files did not pass their check.' }
Write-Host 'Done: the setup is built and signed, and the release files are checked.'
