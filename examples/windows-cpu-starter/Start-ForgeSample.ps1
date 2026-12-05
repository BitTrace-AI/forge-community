#Requires -Version 5.1
param([Parameter(Mandatory=$true)][string]$ForgeExe,[string]$WorkParent=$env:LOCALAPPDATA)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
$exe=(Get-Item -LiteralPath $ForgeExe).FullName
if ((Get-FileHash -LiteralPath $exe).Hash -ne 'c0cdd6fe7c17f93165c9657581fdf83c4ece76beca9486f36c9a8ae33753e103') { throw 'Use the public Forge v1.0.1 Windows CPU executable.' }
$parent=Get-Item -LiteralPath $WorkParent
if (!$parent.PSIsContainer -or $parent.FullName -notmatch '^[A-Za-z]:\\') { throw 'Use an existing local NTFS folder.' }
$run=Join-Path $parent.FullName ('forge-starter-'+[Guid]::NewGuid().ToString('N').Substring(0,12))
if (Test-Path -LiteralPath $run) { throw 'Run folder already exists.' }
$sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$acl=[Security.AccessControl.DirectorySecurity]::new()
$acl.SetSecurityDescriptorSddlForm("O:$($sid)D:P(A;OICI;FA;;;$sid)")
$dir=[IO.DirectoryInfo]::new($run)
if ($PSVersionTable.PSEdition -eq 'Desktop') { $dir.Create($acl) }
else { [IO.FileSystemAclExtensions]::Create($dir,$acl) }
Write-Host "Results: $run"
$utf=[Text.UTF8Encoding]::new($false)
function Write-Text($file,$body){[IO.File]::WriteAllText($file,$body,$utf)}
function Read-Json($file){ ConvertFrom-Json -InputObject ([IO.File]::ReadAllText($file)) }
function Invoke-Forge($verb,$request){
    $i=[Diagnostics.ProcessStartInfo]::new()
    $i.FileName=$exe; $i.Arguments=$verb; $i.WorkingDirectory=$run
    $i.UseShellExecute=$false; $i.CreateNoWindow=$true
    $i.RedirectStandardInput=$true; $i.RedirectStandardOutput=$true; $i.RedirectStandardError=$true
    $i.EnvironmentVariables['FORGE_EXECUTION_REQUEST_BYTES']='1048576'
    $p=[Diagnostics.Process]::Start($i)
    try {
        $stdout=$p.StandardOutput.ReadToEndAsync(); $stderr=$p.StandardError.ReadToEndAsync()
        $stream=[IO.File]::OpenRead($request)
        try {
            if (!$stream.CopyToAsync($p.StandardInput.BaseStream).Wait(90000)) { $p.Kill(); throw "$verb input timed out." }
        } finally { $stream.Dispose(); $p.StandardInput.Close() }
        if (!$p.WaitForExit(90000)) { $p.Kill(); throw "$verb timed out." }
        Write-Text (Join-Path $run "$verb-response.json") $stdout.Result
        if ($stderr.Result) { Write-Text (Join-Path $run "$verb-stderr.txt") $stderr.Result }
        if ($p.ExitCode -ne 0) { throw "$verb failed. See its response in $run." }
        ConvertFrom-Json -InputObject $stdout.Result
    } finally { $p.Dispose() }
}
function Read-Model($ref){
    $path=$ref.file
    if ($path.StartsWith('\\?\')) { $path=$path.Substring(4) }
    $path=[IO.Path]::GetFullPath($path)
    if (!$path.StartsWith(($run.TrimEnd('\')+'\'),[StringComparison]::OrdinalIgnoreCase)) { throw 'Unexpected model path outside this run.' }
    if ((Get-FileHash -LiteralPath $path).Hash -ne $ref.sha256) { throw 'Model checksum mismatch.' }
    [IO.File]::ReadAllText($path)
}
$sample=Join-Path $PSScriptRoot 'sample'
$q=Read-Json (Join-Path $sample 'workflow.json')
$q.workspace='\\?\'+$run
foreach ($split in 'train','development'){
    $file=Join-Path $run "$split.json"
    [IO.File]::Copy((Join-Path $sample "$split.json"),$file)
    $ref=$q.heads[0].($split+'_file')
    if ((Get-FileHash -LiteralPath $file).Hash -ne $ref.sha256) { throw "Synthetic $split checksum mismatch." }
    $ref.file='\\?\'+$file
}
$request=Join-Path $run 'workflow-request.json'
Write-Text $request (ConvertTo-Json -InputObject $q -Depth 50 -Compress)
if (!(Invoke-Forge 'workflow-validate' $request).valid) { throw 'Validation failed.' }
if (!(Invoke-Forge 'workflow-size' $request).known_reservations_sufficient) { throw 'Size check failed.' }
$f=Invoke-Forge 'workflow-run' $request
if ($f.state -ne 'COMPLETED' -or ($f.completed_stages.stage -join ',') -ne 'HEAD,FOUNDRY_COLUMN,CANONICAL_LESO,LESO_TERMINAL') { throw 'Expected four completed stages.' }
$check=Read-Json (Join-Path $sample 'known-answer.json')
$export=Join-Path $run 'sample-export'
$heads=(@($f.head_models | ForEach-Object { Read-Model $_ }) -join ',')
$body='{"heads":['+$heads+'],"model":'+(Read-Model $f.terminal_model)+
    ',"output_directory":'+(ConvertTo-Json -InputObject ('\\?\'+$export) -Compress)+
    ',"parity_input":'+(ConvertTo-Json -InputObject $check.parity_input -Depth 10 -Compress)+
    ',"resources":'+(ConvertTo-Json -InputObject $q.eso.resources -Depth 20 -Compress)+
    ',"schema_version":"bittrace.forge.graph_export_request.v1"}'
$request=Join-Path $run 'export-request.json'
Write-Text $request $body
$null=Invoke-Forge 'export-model' $request
$ref=Read-Json (Join-Path $export 'vectors\core-results.json')
if ($ref.fitting_count -ne 0 -or $ref.rows.Count -ne 8) { throw 'Expected eight reference results with no refit.' }
$actual=@($ref.rows | ForEach-Object {
    if (@($_.rows).Count -ne 1) { throw 'Expected one decision per input.' }
    $_.rows[0].terminal.decision
})
$correct=0
for($n=0;$n -lt 8;$n++){ if($actual[$n] -ceq $check.expected[$n]){$correct++} }
$verdict=[ordered]@{result=$(if($correct -eq 8){'PASS'}else{'FAIL'});stages=4;train_rows=32;development_rows=16;test_rows=8;correct=$correct;expected=$check.expected;actual=$actual;scope='Native Forge frozen-reference decisions; no compiled C or board test.'}
Write-Text (Join-Path $run 'starter-result.json') (ConvertTo-Json -InputObject $verdict -Depth 8)
if($correct -ne 8){throw "Expected 8/8 decisions to match; got $correct/8."}
Write-Host 'PASS: 4 native Forge stages; 8/8 unseen synthetic decisions matched.'
Write-Host 'Generated C was exported but not compiled. No hardware test.'