#Requires -Version 5.1
[CmdletBinding()]
param([string]$ForgeExe,[string]$WorkParent=$env:LOCALAPPDATA)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
if ($ForgeExe) {
    $exe=(Get-Item -LiteralPath $ForgeExe).FullName
    if ((Get-FileHash -LiteralPath $exe).Hash -ne 'c0cdd6fe7c17f93165c9657581fdf83c4ece76beca9486f36c9a8ae33753e103') {
        throw 'Use the public Forge v1.0.1 Windows CPU executable.'
    }
}
$parent=Get-Item -LiteralPath $WorkParent
if (!$parent.PSIsContainer -or $parent.FullName -notmatch '^[A-Za-z]:\\') { throw 'Use an existing local NTFS folder.' }
$run=Join-Path $parent.FullName ('bitlearn-handoff-'+[Guid]::NewGuid().ToString('N').Substring(0,12))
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

function Compact($obj) { ConvertTo-Json -InputObject $obj -Depth 50 -Compress }
function Canonical($obj) {
    if ($null -eq $obj) { return 'null' }
    if ($obj -is [Collections.IDictionary] -or $obj.GetType().FullName -eq 'System.Management.Automation.PSCustomObject') {
        $keys=[string[]]$(if($obj -is [Collections.IDictionary]) { @($obj.Keys) } else { @($obj.PSObject.Properties | ForEach-Object { $_.Name }) })
        if ($null -eq $keys) { return '{}' }
        [array]::Sort($keys,[StringComparer]::Ordinal)
        $parts=@(foreach($key in $keys) {
            $v=if($obj -is [Collections.IDictionary]) { ,$obj[$key] } else { ,$obj.PSObject.Properties[$key].Value }
            (Compact $key)+':'+(Canonical $v)
        })
        return '{'+($parts -join ',')+'}'
    }
    if ($obj -is [array]) {
        $parts=@(foreach($item in $obj) { Canonical $item })
        return '['+($parts -join ',')+']'
    }
    Compact $obj
}
function Hash-Text([string]$body) {
    $sha=[Security.Cryptography.SHA256]::Create()
    try { [BitConverter]::ToString($sha.ComputeHash($utf.GetBytes($body))).Replace('-','').ToLowerInvariant() }
    finally { $sha.Dispose() }
}
function Input-Hex([long]$x) {
    $bytes=[BitConverter]::GetBytes($x)
    if (-not [BitConverter]::IsLittleEndian) { [array]::Reverse($bytes) }
    [BitConverter]::ToString($bytes).Replace('-','').ToLowerInvariant()
}
function Write-Json($name,$obj) { Write-Text (Join-Path $run $name) (Canonical $obj) }

# The generator knows the injected condition. Analysis functions receive only
# samples and the preassigned split. Never pass the fixture ledger to discovery.
$truth=@{}
$rng=[Random]::new(61)
$raw=[Collections.Generic.List[object]]::new()
$globalIndex=0
foreach ($spec in @('DISCOVERY:12','TRAIN:32','DEVELOPMENT:16','TEST:40')) {
    $split,$count=$spec.Split(':')
    if ($split -eq 'TEST') { $rng=[Random]::new(82703) } # independent fixture draw
    $classes=@(0..([int]$count-1) | ForEach-Object { $_ % 2 })
    for ($i=$classes.Count-1; $i -gt 0; $i--) {
        $k=$rng.Next($i+1); $old=$classes[$i]; $classes[$i]=$classes[$k]; $classes[$k]=$old
    }
    foreach ($class in $classes) {
        $id='run-{0:d3}' -f $globalIndex; $globalIndex++
        $truth[$id]=if($class -eq 0){ 'REFERENCE' }else{ 'TARGET' }
        $a=$rng.NextDouble()*6.28318530718; $b=$rng.NextDouble()*6.28318530718
        $amplitude=$rng.Next(850,1151)
        for ($i=0; $i -lt 128; $i++) {
            $lo=[Math]::Sin(2*[Math]::PI*8*$i/64+$a)
            $hi=[Math]::Sin(2*[Math]::PI*20*$i/64+$b)
            if ($i -lt 16) { $signal=($lo+$hi)/[Math]::Sqrt(2) }
            elseif ($class -eq 0) { $signal=$lo }
            else { $signal=$hi }
            $raw.Add([pscustomobject]@{ recording_id=$id; split=$split; sample_index=$i; seconds=$i/64; acceleration=[int][Math]::Round($amplitude*$signal+$rng.Next(-50,51)) })
        }
    }
}
$rawPath=Join-Path $run 'raw-unlabeled.csv'
$raw | Export-Csv -LiteralPath $rawPath -Encoding UTF8
$groups=@(Import-Csv -LiteralPath $rawPath | Group-Object recording_id)
function Power($g,[int]$n,[int]$hz) {
    if ($g.Group.Count -lt $n) { throw "Missing samples: $($g.Name)" }
    $re=$im=0.0
    for ($i=0;$i -lt $n;$i++) {
        if ([int]$g.Group[$i].sample_index -ne $i) { throw "Unexpected sample index: $($g.Name)" }
        $angle=2*[Math]::PI*$i*$hz/64
        $x=[int]$g.Group[$i].acceleration
        $re+=$x*[Math]::Cos($angle); $im+=$x*[Math]::Sin($angle)
    }
    ($re*$re+$im*$im)/($n*$n)
}
function Fraction($g,$n,$low,$high) {
    $l=Power $g $n $low; $h=Power $g $n $high
    if ($l+$h -le 1e-12) { throw "No measurable band power: $($g.Name)" }
    $h/($l+$h)
}
function Find-Inputs($discovery) {
    $wins=@{}
    $scan=@(4,8,12,16,20,24,28)
    foreach($g in $discovery) {
        $peak=($scan | ForEach-Object { [pscustomobject]@{ hz=$_; p=(Power $g 128 $_) } } |
            Sort-Object -Property @{Expression='p';Descending=$true},hz | Select-Object -First 1).hz
        if(!$wins.ContainsKey($peak)) { $wins[$peak]=0 }
        $wins[$peak]++
    }
    $bands=@($wins.GetEnumerator() | Sort-Object -Property @{Expression='Value';Descending=$true},Key | Select-Object -First 2 | ForEach-Object { [int]$_.Key } | Sort-Object)
    if ($bands.Count -ne 2) { throw 'Two recurring spectral peaks were not observed.' }
    $gaps=@(foreach($n in @(16,32,64,128)) {
        $values=@($discovery | ForEach-Object { Fraction $_ $n $bands[0] $bands[1] } | Sort-Object)
        $middle=[int][Math]::Floor($values.Count/2)
        [pscustomobject]@{ window_samples=$n; median_gap=($values[$middle]-$values[$middle-1]) }
    })
    $choice=$gaps | Where-Object { $_.median_gap -ge 0.50 } | Select-Object -First 1
    if (!$choice) { throw 'No repeatable separation in the unlabeled discovery fixture.' }
    [ordered]@{ sample_hz=64; discovery_recordings=$discovery.Count; candidate_bins_hz=$scan; winner_counts=@($wins.GetEnumerator() | Sort-Object Key | ForEach-Object { [ordered]@{ hz=$_.Key; count=$_.Value } }); tested_windows=$gaps; samples=$choice.window_samples; bands_hz=$bands; feature='high_band_fraction_milli'; scale=1000; window_start_sample=0; missing='reject'; selection='Shortest window with center gap >= 0.50; fixture heuristic, not a classifier.' }
}
$discovery=@($groups | Where-Object { $_.Group[0].split -eq 'DISCOVERY' })
$plan=Find-Inputs $discovery
Write-Json 'input-plan.json' $plan
$inputRows=@(foreach($g in $groups) {
    $v=[long][Math]::Round(1000*(Fraction $g $plan.samples $plan.bands_hz[0] $plan.bands_hz[1]))
    [pscustomobject]@{ recording_id=$g.Name; split=$g.Group[0].split; high_band_fraction_milli=$v; input_hex=(Input-Hex $v) }
})
$inputPath=Join-Path $run 'forge-inputs-unlabeled.csv'
$inputRows | Export-Csv -LiteralPath $inputPath -Encoding UTF8
$planHash=(Get-FileHash -LiteralPath (Join-Path $run 'input-plan.json')).Hash.ToLowerInvariant()
$rowsHash=(Get-FileHash -LiteralPath $inputPath).Hash.ToLowerInvariant()
Write-Json 'discovery-lock.json' ([ordered]@{ plan_sha256=$planHash; unlabeled_rows_sha256=$rowsHash; labels_consulted=$false })
Write-Host "Discovery froze $($plan.samples) samples and $($plan.bands_hz -join '/') Hz. Inspect input-plan.json and forge-inputs-unlabeled.csv."
if (!$ForgeExe) { Write-Host 'Stopped before joining any labels or running Forge.'; return }

# Train/development get labels only after discovery is frozen. Test labels
# stay out of every fit request and are first read after frozen replay.
$q=Read-Json (Join-Path $PSScriptRoot 'workflow-template.json')
$q.workspace='\\?\'+$run
$q.dataset_version='synthetic-waveform-handoff-v1'
$q.roles.reference_label='lower-tone'
$q.roles.target_label='higher-tone'
$h=$q.heads[0]
$h.plan.sensor.channel='synthetic-acceleration'
$h.plan.feature_order=@('high_band_fraction_milli')
$h.plan.PSObject.Properties.Remove('identity_sha256')
$h.plan | Add-Member NoteProperty identity_sha256 (Hash-Text (Canonical $h.plan))
foreach($split in @('TRAIN','DEVELOPMENT')) {
    $batchRows=@($inputRows | Where-Object { $_.split -eq $split } | ForEach-Object {
        if (!$truth.ContainsKey($_.recording_id)) { throw 'Missing verified fixture label.' }
        [ordered]@{eligible=$true;input_hex=$_.input_hex;origin_id=$_.recording_id;role=$truth[$_.recording_id];row_id=$_.recording_id+'-w000'}
    })
    # Keys in identity-bearing objects are in canonical lexical order.
    $batch=[ordered]@{head_plan=$h.plan.identity_sha256;rows=$batchRows;schema_version='bittrace.forge.head_source_batch.v1';sensor=$h.plan.sensor.identity;split_class=$split}
    $batch['identity_sha256']=Hash-Text (Canonical $batch)
    $name=$split.ToLowerInvariant()
    $file=Join-Path $run ($name+'.json')
    Write-Json ($name+'.json') $batch
    $ref=$h.($name+'_file')
    $ref.file='\\?\'+$file
    $ref.sha256=(Get-FileHash -LiteralPath $file).Hash.ToLowerInvariant()
}

function Reidentify($obj) {
    $obj.PSObject.Properties.Remove('identity_sha256')
    $obj | Add-Member NoteProperty identity_sha256 (Hash-Text (Canonical $obj))
}
function Limits($obj,$population,$generations,$cap,$retry) {
    $obj.population_size=$population; $obj.generation_limit=$generations
    $obj.candidate_limit=$cap; $obj.construction_retry_limit=$retry
    Reidentify $obj
}
$sweepRoot=$run
$base=Canonical $q
$grid=@(foreach($seed in @(23,59,101)) {
    foreach($budget in @(@(8,8),@(16,16))) {
        foreach($mutation in @(1,2)) {
            foreach($maxDepth in @(1,2)) {
                [ordered]@{ id=('s{0}-p{1}-g{2}-m{3}of4-d{4}' -f $seed,$budget[0],$budget[1],$mutation,$maxDepth); seed=$seed; population=$budget[0]; generations=$budget[1]; mutation_numerator=$mutation; terminal_depth=$maxDepth }
            }
        }
    }
})
Write-Json 'sweep-plan.json' ([ordered]@{ candidates=$grid; selection='Highest development balanced accuracy, then lower search budget, then lexical candidate ID'; test_minimum_accuracy=0.95; fixed_baseline='TARGET if high_band_fraction_milli >= 500, else REFERENCE' })
function Fit-Candidate($setting) {
    $run=Join-Path $sweepRoot $setting.id
    $private=[IO.DirectoryInfo]::new($run)
    if ($PSVersionTable.PSEdition -eq 'Desktop') { $private.Create($acl) }
    else { [IO.FileSystemAclExtensions]::Create($private,$acl) }
    $v=ConvertFrom-Json -InputObject $base
    $v.workspace='\\?\'+$run
    $head=$v.heads[0]
    foreach($split in @('train','development')) {
        $path=Join-Path $run ($split+'.json')
        [IO.File]::Copy((Join-Path $sweepRoot ($split+'.json')),$path)
        $head.($split+'_file').file='\\?\'+$path
    }
    $p=[int]$setting.population; $g=[int]$setting.generations; $cap=$p*$g
    $column=$head.column
    $column.search.seed=$setting.seed
    $column.search.mutation_probability=if($setting.mutation_numerator -eq 1){ @(1,4) }else{ @(1,2) }
    $column.search.population_size=$p; $column.search.generation_count=$g
    Limits $column.resources $p $g $cap 1
    $leso=$v.lesos[0]
    $leso.search.seed=$setting.seed
    $leso.search.population_size=$p; $leso.search.generation_limit=$g
    $leso.search.unique_candidate_limit=$cap; $leso.search.candidate_retry_limit=(2*$cap)
    Limits $leso.resources $p $g $cap (2*$cap)
    $v.eso.search.population_size=$p; $v.eso.search.generation_count=$g
    $v.eso.search.depths=@(1..$setting.terminal_depth)
    $v.eso.search.retry_limit=(2*$cap)
    Limits $v.eso.resources $p $g $cap (2*$cap)
    $request=Join-Path $run 'workflow-request.json'
    Write-Json 'workflow-request.json' $v
    if (!(Invoke-Forge 'workflow-validate' $request).valid) { throw "Forge refused $($setting.id)." }
    if (!(Invoke-Forge 'workflow-size' $request).known_reservations_sufficient) { throw "Size check failed for $($setting.id)." }
    $f=Invoke-Forge 'workflow-run' $request
    if ($f.state -ne 'COMPLETED' -or ($f.completed_stages.stage -join ',') -ne 'HEAD,FOUNDRY_COLUMN,CANONICAL_LESO,LESO_TERMINAL') { throw "Incomplete evolution: $($setting.id)" }
    $columnCounts=$f.completed_stages[1].report.counts_and_stopping
    if ($columnCounts.generation_count_completed -ne $g -or $columnCounts.logical_evaluations -ne $cap) { throw "Unexpected completed Column budget: $($setting.id)" }
    $metric=($f.completed_stages[-1].report.selected_metrics | Where-Object { $_.json_pointer -eq '/result/native_result/selected/candidate/development/balanced_accuracy' }).value
    if ($null -eq $metric -or $metric.denominator -le 0) { throw 'Development metric missing.' }
    [pscustomobject]@{ id=$setting.id; development_ba=($metric.numerator/$metric.denominator); budget=$cap; column_logical_evaluations=$columnCounts.logical_evaluations; column_generations=$columnCounts.generation_count_completed; terminal_sha256=$f.terminal_model.sha256 }
}
$sw=@(foreach($setting in $grid) {
    $candidate=Fit-Candidate $setting
    Write-Host ("{0}: development balanced accuracy {1:P1}" -f $candidate.id,$candidate.development_ba)
    $candidate
})
$sw | Export-Csv -LiteralPath (Join-Path $run 'development-sweep.csv') -Encoding UTF8
$winner=$sw | Sort-Object -Property @{Expression='development_ba';Descending=$true},budget,id | Select-Object -First 1
Write-Json 'winner-lock.json' $winner
$run=Join-Path $sweepRoot $winner.id
$f=Read-Json (Join-Path $run 'workflow-run-response.json')
if ($f.terminal_model.sha256 -ne $winner.terminal_sha256) { throw 'Winner does not match frozen receipt.' }
$test=@($inputRows | Where-Object { $_.split -eq 'TEST' })
$export=Join-Path $run 'sample-export'
$parity=[ordered]@{rows=@($test | ForEach-Object { [ordered]@{inputs_hex=@($_.input_hex)} })}
$heads=(@($f.head_models | ForEach-Object { Read-Model $_ }) -join ',')
$body='{"heads":['+$heads+'],"model":'+(Read-Model $f.terminal_model)+
    ',"output_directory":'+(Compact ('\\?\'+$export))+
    ',"parity_input":'+(Canonical $parity)+',"resources":'+(Canonical $q.eso.resources)+
    ',"schema_version":"bittrace.forge.graph_export_request.v1"}'
$request=Join-Path $run 'export-request.json'
Write-Text $request $body
$null=Invoke-Forge 'export-model' $request
$ref=Read-Json (Join-Path $export 'vectors\core-results.json')
if ($ref.fitting_count -ne 0 -or $ref.rows.Count -ne $test.Count) { throw 'Expected held-out reference decisions without refitting.' }
$actual=@($ref.rows | ForEach-Object { $_.rows[0].terminal.decision })
$predictions=@(for($i=0;$i -lt $test.Count;$i++) {
    $id=$test[$i].recording_id
    $fixed=if($test[$i].high_band_fraction_milli -ge 500){ 'TARGET' }else{ 'REFERENCE' }
    [ordered]@{recording_id=$id;expected=$truth[$id];actual=$actual[$i];match=($truth[$id] -ceq $actual[$i]);fixed_baseline=$fixed;fixed_match=($truth[$id] -ceq $fixed)}
})
$correct=@($predictions | Where-Object { $_.match }).Count
if ((Get-FileHash -LiteralPath $inputPath).Hash -ne $rowsHash -or
    (Get-FileHash -LiteralPath (Join-Path $sweepRoot 'input-plan.json')).Hash -ne $planHash) { throw 'Discovery artifacts changed.' }
$fixedCorrect=@($predictions | Where-Object { $_.fixed_match }).Count
$run=$sweepRoot
Write-Json 'handoff-result.json' ([ordered]@{train=32;development=16;test=$test.Count;correct=$correct;accuracy=($correct/$test.Count);fixed_correct=$fixedCorrect;candidates=$sw.Count;column_logical_evaluations=($sw | Measure-Object -Property column_logical_evaluations -Sum).Sum;winner=$winner.id;native_stages=4;refits=$ref.fitting_count;predictions=$predictions;scope='Synthetic workstation smoke test. No compiled C, device or field validation.'})
if (($correct/$test.Count) -lt 0.95) { throw "Held-out fixture missed 95%: $correct/$($test.Count)." }
Write-Host "PASS: $($sw.Count) native Forge campaigns, each with 4 stages; $correct/$($test.Count) held-out synthetic decisions matched with no refit. Fixed baseline: $fixedCorrect/$($test.Count)."

