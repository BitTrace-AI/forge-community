#Requires -Version 5.1
param(
    [Parameter(Mandatory=$true)][string]$ForgeExe,
    [string]$WorkParent = $env:LOCALAPPDATA,
    [switch]$StrictMasks
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$exe = (Get-Item -LiteralPath $ForgeExe).FullName
if ((Get-FileHash -LiteralPath $exe).Hash -ne 'c0cdd6fe7c17f93165c9657581fdf83c4ece76beca9486f36c9a8ae33753e103') {
    throw 'Use the verified Forge Windows x64 CPU v1.0.1 executable.'
}
$parent = Get-Item -LiteralPath $WorkParent
if (!$parent.PSIsContainer -or $parent.FullName -notmatch '^[A-Za-z]:\\') {
    throw 'Choose an existing local NTFS folder.'
}
$drive = [IO.DriveInfo]::new($parent.Root.FullName)
if ($drive.DriveType -ne 'Fixed' -or $drive.DriveFormat -ne 'NTFS') { throw 'Use a fixed local NTFS volume.' }
for ($p=$parent; $null -ne $p; $p=$p.Parent) {
    if ($p.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Do not use a junction or linked folder.' }
}
# Same owner-only creation as the public Windows CPU starter. Each native fit gets a fresh root.
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$acl = [Security.AccessControl.DirectorySecurity]::new()
$acl.SetSecurityDescriptorSddlForm("O:$($sid)D:P(A;OICI;FA;;;$sid)")
function New-MulticlassWorkspace([string]$Path) {
    if (Test-Path -LiteralPath $Path) { throw 'Attempt already exists.' }
    $dir = [IO.DirectoryInfo]::new($Path)
    if ($PSVersionTable.PSEdition -eq 'Desktop') { $dir.Create($acl) }
    else { [IO.FileSystemAclExtensions]::Create($dir,$acl) }
}
$run = Join-Path $parent.FullName ('forge-bands-'+[Guid]::NewGuid().ToString('N').Substring(0,12))
New-MulticlassWorkspace $run
foreach ($name in 'tone-4hz','tone-8hz','tone-16hz') { New-MulticlassWorkspace (Join-Path $run $name) }
Write-Host "Results: $run"
$manifest = Join-Path $PSScriptRoot 'Cargo.toml'
$target = Join-Path $run 'target'
cargo test --manifest-path $manifest --target-dir $target --locked --offline --jobs 2 -- --test-threads=1
if ($LASTEXITCODE -ne 0) { throw 'Unit tests failed. Check the Rust toolchain and offline dependencies.' }
$policy = if ($StrictMasks) { 'strict' } else { 'report' }
cargo run --manifest-path $manifest --target-dir $target --locked --offline --jobs 2 -- $exe $run $policy
if ($LASTEXITCODE -ne 0) { throw "Review the reported error and keep the evidence in $run." }
