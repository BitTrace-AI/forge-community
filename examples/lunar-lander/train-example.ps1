#Requires -Version 5.1
# Windows CPU 1.0.1. Starts a fresh, small experiment using only public downloads.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$GameExe,
    [Parameter(Mandatory)][string]$ForgeExe,
    [Parameter(Mandatory)][string]$WorkflowTemplate,
    [Parameter(Mandatory)][string]$OutDir,
    [ValidateRange(1, 2147483640)][int]$Seed = 23,
    [ValidateRange(4, 16)][int]$Population = 8,
    [ValidateRange(4, 16)][int]$Generations = 8
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$utf8 = [Text.UTF8Encoding]::new($false)

function Resolve-PinnedFile($Path, $Expected) {
    $full = (Get-Item -LiteralPath $Path).FullName
    if ((Get-FileHash -LiteralPath $full -Algorithm SHA256).Hash -ne $Expected) {
        throw "Wrong version or digest for $full. Use the three downloads in the build guide."
    }
    return $full
}

function ConvertTo-CompactJson($Object) {
    ConvertTo-Json -InputObject $Object -Depth 80 -Compress
}

function Get-TextDigest([string]$Text) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { [BitConverter]::ToString($sha.ComputeHash($utf8.GetBytes($Text))).Replace('-','').ToLowerInvariant() }
    finally { $sha.Dispose() }
}

function Write-JsonFile($Path, $Object) {
    [IO.File]::WriteAllText($Path, (ConvertTo-CompactJson $Object), $utf8)
}

function Update-Identity($Object) {
    # All fields of these pinned starter objects occur in canonical key order.
    $unsigned = [ordered]@{}
    foreach ($property in $Object.PSObject.Properties) {
        if ($property.Name -ne 'identity_sha256') { $unsigned[$property.Name] = $property.Value }
    }
    $Object.identity_sha256 = Get-TextDigest (ConvertTo-CompactJson $unsigned)
}

function New-ForgeDirectory($Path) {
    if (Test-Path -LiteralPath $Path) { throw "Choose a fresh output path. Already exists: $Path" }
    $sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    $acl = [Security.AccessControl.DirectorySecurity]::new()
    $acl.SetSecurityDescriptorSddlForm("O:${sid}D:P(A;OICI;FA;;;$sid)")
    $info = [IO.DirectoryInfo]::new($Path)
    if ($PSVersionTable.PSEdition -eq 'Desktop') { $info.Create($acl) }
    else { [IO.FileSystemAclExtensions]::Create($info, $acl) }
}

function Invoke-Stage($Verb, $InputPath, $WorkingDir) {
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $ForgeExe
    $start.Arguments = $Verb
    $start.WorkingDirectory = $WorkingDir
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardInput = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.EnvironmentVariables['FORGE_EXECUTION_REQUEST_BYTES'] = [string][Math]::Max(1048576L, (Get-Item $InputPath).Length)
    $proc = [Diagnostics.Process]::Start($start)
    try {
        $out = $proc.StandardOutput.ReadToEndAsync()
        $err = $proc.StandardError.ReadToEndAsync()
        $inputStream = [IO.File]::OpenRead($InputPath)
        try {
            if (!$inputStream.CopyToAsync($proc.StandardInput.BaseStream).Wait(30000)) { throw "$Verb input timed out" }
        } finally { $inputStream.Dispose(); $proc.StandardInput.Close() }
        if (!$proc.WaitForExit(240000)) { throw "$Verb timed out in $WorkingDir" }
        $responseFile = Join-Path $WorkingDir "$Verb-response.json"
        [IO.File]::WriteAllText($responseFile, $out.Result, $utf8)
        if ($err.Result) { [IO.File]::WriteAllText((Join-Path $WorkingDir "$Verb.stderr"), $err.Result, $utf8) }
        if ($proc.ExitCode -ne 0) { throw "$Verb failed. See $responseFile" }
        return (ConvertFrom-Json -InputObject $out.Result)
    } finally {
        if (!$proc.HasExited) { $proc.Kill(); $proc.WaitForExit() }
        $proc.Dispose()
    }
}

function Get-BalancedTicks($Records, $Decision, $PerClass) {
    # The game writes one complete episode at a time. Sample across the whole split.
    $groups = @($Records | Where-Object { $_.$Decision -in '0','1' } | Group-Object -Property $Decision)
    if ($groups.Count -ne 2) { throw "Both classes are required for $Decision" }
    foreach ($group in ($groups | Sort-Object Name)) {
        if ($group.Count -lt $PerClass) { throw "Too few examples for $Decision class $($group.Name)" }
        for ($i=0; $i -lt $PerClass; $i++) {
            $group.Group[[int][Math]::Floor(($i + 0.5) * $group.Count / $PerClass)]
        }
    }
}

function Get-InputHex($Record, [string[]]$Features) {
    $words = foreach ($name in $Features) {
        $bytes = [BitConverter]::GetBytes([int64]$Record.$name)
        if (![BitConverter]::IsLittleEndian) { [Array]::Reverse($bytes) }
        [BitConverter]::ToString($bytes).Replace('-','').ToLowerInvariant()
    }
    return ($words -join '')
}

function Write-Batch($Records, $Features, $Decision, $Split, $Plan, $Path) {
    # These ordered keys are the canonical JSON order used by the public starter.
    $rows = @(foreach ($record in $Records) {
        $id = "$($record.episode)-$($record.tick)"
        [ordered]@{
            eligible=$true; input_hex=(Get-InputHex $record $Features); origin_id=$id
            role=$(if ($record.$Decision -eq '1') { 'TARGET' } else { 'REFERENCE' }); row_id=$id
        }
    })
    $batch = [ordered]@{
        head_plan=$Plan.identity_sha256; rows=$rows; schema_version='bittrace.forge.head_source_batch.v1'
        sensor=$Plan.sensor.identity; split_class=$Split
    }
    $identity = Get-TextDigest (ConvertTo-CompactJson $batch)
    $batch.Insert(1, 'identity_sha256', $identity)
    Write-JsonFile $Path $batch
    return [ordered]@{file=('\\?\'+$Path); sha256=(Get-FileHash -LiteralPath $Path).Hash.ToLowerInvariant()}
}

function Read-PinnedModel($Ref, $Root) {
    $path = $Ref.file
    if ($path.StartsWith('\\?\')) { $path = $path.Substring(4) }
    $path = [IO.Path]::GetFullPath($path)
    if (!$path.StartsWith(($Root+'\'), [StringComparison]::OrdinalIgnoreCase)) { throw "Unexpected model path: $path" }
    if ((Get-FileHash -LiteralPath $path).Hash -ne $Ref.sha256) { throw "Model digest mismatch: $path" }
    [IO.File]::ReadAllText($path)
}

$GameExe = Resolve-PinnedFile $GameExe 'b1fcac8c04b357b85153627562bf53075d232c041a35ad960fc96654c7438eff'
$ForgeExe = Resolve-PinnedFile $ForgeExe 'c0cdd6fe7c17f93165c9657581fdf83c4ece76beca9486f36c9a8ae33753e103'
$WorkflowTemplate = (Get-Item -LiteralPath $WorkflowTemplate).FullName
$templateBytes = [IO.File]::ReadAllBytes($WorkflowTemplate)
$templateText = [Text.UTF8Encoding]::new($false, $true).GetString($templateBytes).Replace("`r`n","`n")
if ((Get-TextDigest $templateText) -ne '991c467cc541311f9e69c41dbf7bf699b0a4a0cbcd1e5b0cb9d0abda0c729419') {
    throw 'Use sample/workflow.json from the pinned public Windows CPU starter, with LF or CRLF line endings.'
}
$OutDir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir)
$parent = Get-Item -LiteralPath (Split-Path -Parent $OutDir)
if (!$parent.PSIsContainer -or $OutDir -notmatch '^[A-Za-z]:\\') { throw 'Choose a folder on a local NTFS drive.' }
& $GameExe check-forge --forge-exe $ForgeExe
if ($LASTEXITCODE -ne 0) { throw 'Native Forge capability/schema discovery failed.' }
New-ForgeDirectory $OutDir
$data = Join-Path $OutDir 'data'
& $GameExe dataset --teacher score --train 4 --validation 3 --out $data
if ($LASTEXITCODE -ne 0) { throw 'Demonstration generation failed.' }
& $GameExe dataset --audit $data
if ($LASTEXITCODE -ne 0) { throw 'Demonstration audit failed.' }
$train = @(Import-Csv -LiteralPath (Join-Path $data 'train.csv'))
$validation = @(Import-Csv -LiteralPath (Join-Path $data 'development.csv'))
# Reserve the third validation seed on every course for diagnostics after fitting.
$dev = @($validation | Where-Object { $_.episode -notlike '*-200002' })
$test = @($validation | Where-Object { $_.episode -like '*-200002' })
$featuresByDecision = [ordered]@{
    main=@('score_pulse'); rotate=@('score_rate_abs','spin_abs'); right=@('score_rate')
}
$policy = [ordered]@{
    schema_version='bittrace.lander.forge_policy.v1'; feature_count=64
    feature_contract_sha256=([IO.File]::ReadAllText((Join-Path $data 'feature-contract.sha256')).Trim())
    models=[ordered]@{}
}
$results = [ordered]@{}
foreach ($decision in $featuresByDecision.Keys) {
    $dir = Join-Path $OutDir $decision
    New-ForgeDirectory $dir
    $features = $featuresByDecision[$decision]
    $q = ConvertFrom-Json -InputObject $templateText
    $q.workspace = '\\?\'+$dir
    $q.customer.owner = 'Lunar Lander teaching example'
    $q.dataset_version = 'lander-arcade-demo-v1'
    $q.roles.reference_label = "$decision-off"
    $q.roles.target_label = "$decision-on"
    $q.roles.physical_role = Get-TextDigest "lander:$decision"
    $q.eso.application_plan_identity = Get-TextDigest "lander-controls:$decision"
    $q.eso.target_identity = $q.roles.physical_role
    $head = $q.heads[0]
    $head.id = $decision
    $q.lesos[0].id = "$decision-leso"
    $q.lesos[0].columns = @($decision)
    $head.column.search.seed = $Seed
    $q.lesos[0].search.seed = $Seed + 1
    foreach ($resources in @($head.column.resources, $q.lesos[0].resources, $q.eso.resources)) {
        $resources.population_size = $Population
        $resources.generation_limit = $Generations
        $resources.candidate_limit = $Population * $Generations
        if ($resources.candidate_limit -gt 64) { $resources.max_history_bytes = 268435456 }
        Update-Identity $resources
    }
    $head.column.search.population_size = $q.lesos[0].search.population_size = $q.eso.search.population_size = $Population
    $head.column.search.generation_count = $q.lesos[0].search.generation_limit = $q.eso.search.generation_count = $Generations
    $q.lesos[0].search.unique_candidate_limit = $Population * $Generations
    $plan = $head.plan
    $plan.head_id = $decision
    $plan.feature_order = $features
    $plan.encoding.bits_per_feature = @(foreach ($name in $features) { [int](64 / $features.Count) })
    $plan.representation.feature_count = $features.Count
    $plan.representation.source_implementation = Get-TextDigest ('lander-csv/int64-le/'+($features -join ','))
    $plan.sensor.channel = "arcade-$decision"
    $plan.sensor.identity = Get-TextDigest ('simulator/sensors/'+($features -join ','))
    Update-Identity $plan
    $head.train_file = Write-Batch @(Get-BalancedTicks $train $decision 64) $features $decision 'TRAIN' $plan (Join-Path $dir 'train.json')
    $head.development_file = Write-Batch @(Get-BalancedTicks $dev $decision 32) $features $decision 'DEVELOPMENT' $plan (Join-Path $dir 'development.json')
    $request = Join-Path $dir 'workflow.json'
    Write-JsonFile $request $q
    if (!(Invoke-Stage 'workflow-validate' $request $dir).valid) { throw "Invalid $decision workflow" }
    if (!(Invoke-Stage 'workflow-size' $request $dir).known_reservations_sufficient) {
        throw "Insufficient $decision resources. Inspect $(Join-Path $dir 'workflow-size-response.json')."
    }
    $fit = Invoke-Stage 'workflow-run' $request $dir
    if ($fit.state -ne 'COMPLETED' -or ($fit.completed_stages.stage -join ',') -ne 'HEAD,FOUNDRY_COLUMN,CANONICAL_LESO,LESO_TERMINAL') {
        throw "Incomplete $decision training run"
    }
    $checks = @(Get-BalancedTicks $test $decision 16)
    $rows = @(foreach ($row in $checks) { @{ inputs_hex=@((Get-InputHex $row $features)) } })
    $export = Join-Path $dir 'export'
    # Keep the exporter’s integer model payloads intact on Windows PowerShell 5.1.
    $heads = @($fit.head_models | ForEach-Object { Read-PinnedModel $_ $dir })
    $body = '{"heads":['+($heads -join ',')+'],"model":'+(Read-PinnedModel $fit.terminal_model $dir)+
        ',"output_directory":'+(ConvertTo-CompactJson ('\\?\'+$export))+
        ',"parity_input":'+(ConvertTo-CompactJson @{rows=$rows})+
        ',"resources":'+(ConvertTo-CompactJson $q.eso.resources)+
        ',"schema_version":"bittrace.forge.graph_export_request.v1"}'
    $exportRequest = Join-Path $dir 'export-request.json'
    [IO.File]::WriteAllText($exportRequest, $body, $utf8)
    $null = Invoke-Stage 'export-model' $exportRequest $dir
    $ref = ConvertFrom-Json -InputObject ([IO.File]::ReadAllText((Join-Path $export 'vectors\core-results.json')))
    if ($ref.fitting_count -ne 0 -or $ref.rows.Count -ne $checks.Count) { throw "Unexpected $decision reference result count" }
    $correct = 0
    for ($i=0; $i -lt $checks.Count; $i++) {
        $value = $ref.rows[$i].rows[0].terminal.decision
        if ($value -notin 'TARGET','REFERENCE') { throw "Unexpected $decision class: $value" }
        if (($value -eq 'TARGET') -eq ($checks[$i].$decision -eq '1')) { $correct++ }
    }
    Write-Output "$decision | four native stages completed | $correct/$($checks.Count) balanced diagnostic ticks agree with teacher"
    $results[$decision] = [ordered]@{
        train_rows=128; development_rows=64; diagnostic_rows=$checks.Count; diagnostic_matches=$correct
        terminal_model_sha256=$fit.terminal_model.sha256
    }
    $policy.models[$decision] = [ordered]@{ features=(,$features); export_request="$decision/export-request.json" }
}
$candidate = Join-Path $OutDir 'candidate.json'
Write-JsonFile $candidate $policy
Write-JsonFile (Join-Path $OutDir 'training-summary.json') ([ordered]@{
    seed=$Seed; population=$Population; generations=$Generations; decisions=$results
})
Write-Output "Development candidate for whole-round reference evaluation: $candidate"
