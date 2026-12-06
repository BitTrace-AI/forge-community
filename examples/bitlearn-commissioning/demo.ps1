# Offline teaching fixture. No Forge install, dependencies, or hardware needed.
# Run: .\demo.ps1 -OutputDirectory .\demo-output
[CmdletBinding()]
param([string]$OutputDirectory = '.\demo-output')
$ErrorActionPreference = 'Stop'
$rows = [System.Collections.Generic.List[object]]::new()
$cases = [ordered]@{
    'stable-low' = @(8,8,8,8)
    'stable-high' = @(20,20,20,20)
    'brief-burst' = @(20,8,8,8)
    'mixed-to-high' = @(0,20,20,20)
    'mixed-throughout' = @(0,0,0,0)
    'missing-tail' = @(0,20,20,-1)
}
function Add-Clip($id, $phase, $tones, $gain) {
    for ($i=0; $i -lt 256; $i++) {
        $tone = $tones[[Math]::Floor($i / 64)]
        if ($tone -eq -1 -and $i % 64 -ge 32) { continue }
        if ($tone -eq -1) { $tone = 20 }
        $a = 2*[Math]::PI*$i/64
        $x = if ($tone -eq 0) { ([Math]::Sin(8*$a)+[Math]::Sin(20*$a))/[Math]::Sqrt(2) } else { [Math]::Sin($tone*$a) }
        $rows.Add([pscustomobject]@{ clip_id=$id; split=$phase; sample=$i; seconds=$i/64; accel=$gain*$x })
    }
}
for ($i=0; $i -lt 6; $i++) {
    Add-Clip ("fit-$i") 'fit' @(8,8,8,8) (0.88+0.04*$i)
    Add-Clip ("cal-$i") 'cal' @(8,8,8,8) (0.90+0.04*$i)
}
Add-Clip 'survey-a' 'survey' @(8,8,8,8) 1
Add-Clip 'survey-b' 'survey' @(20,20,20,20) 1
Add-Clip 'survey-c' 'survey' @(8,0,20,20) 1
$caseNames = @($cases.Keys)
for ($i=0; $i -lt $caseNames.Count; $i++) {
    Add-Clip ("eval-$i") 'eval' $cases[$caseNames[$i]] 1
}
$null = New-Item -ItemType Directory -Force -Path $OutputDirectory
$csv = Join-Path $OutputDirectory 'synthetic-acceleration.csv'
$rows | Export-Csv -Encoding UTF8 -LiteralPath $csv

function View($clipRows, [int]$start, [int]$n) {
    $window = @($clipRows | Where-Object { [int]$_.sample -ge $start -and [int]$_.sample -lt ($start+$n) })
    if ($window.Count -ne $n) { return $null }
    $squares = $loRe = $loIm = $hiRe = $hiIm = 0.0
    for ($j=0; $j -lt $n; $j++) {
        if ([int]$window[$j].sample -ne $start+$j) { return $null }
        $x = [double]$window[$j].accel
        $a = 2*[Math]::PI*$j/64
        $squares += $x*$x
        $loRe += $x*[Math]::Cos(8*$a); $loIm += $x*[Math]::Sin(8*$a)
        $hiRe += $x*[Math]::Cos(20*$a); $hiIm += $x*[Math]::Sin(20*$a)
    }
    $lo = $loRe*$loRe+$loIm*$loIm
    $hi = $hiRe*$hiRe+$hiIm*$hiIm
    if ($lo+$hi -le 1e-12) { return $null }
    [pscustomobject]@{ rms=[Math]::Sqrt($squares/$n); hi=$hi/($lo+$hi) }
}
function Call($v) {
    if ($null -eq $v) { 'unknown' }
    elseif ($v.hi -ge 0.75) { 'high' }
    elseif ($v.hi -le 0.25) { 'low' }
    else { 'unknown' }
}
$groups = @(Import-Csv -LiteralPath $csv | Group-Object clip_id)
# Exploratory spectral/temporal sweep on an unlabeled development split.
# Keep all scanned bins, including those that are not selected.
$survey = @(
    foreach ($g in $groups | Where-Object { $_.Name -like 'survey-*' }) {
        foreach ($n in @(16,32,64,128)) {
            foreach ($start in @(0,32,64)) {
                $window = @($g.Group | Where-Object { [int]$_.sample -ge $start -and [int]$_.sample -lt ($start+$n) })
                $bins = @(4,8,12,16,20,24)
                foreach ($hz in $bins) {
                    $re = $im = 0.0
                    for ($j=0; $j -lt $n; $j++) {
                        $phase = 2*[Math]::PI*$hz*$j/64
                        $x = [double]$window[$j].accel
                        $re += $x*[Math]::Cos($phase); $im += $x*[Math]::Sin($phase)
                    }
                    [pscustomobject]@{ clip_id=$g.Name; start_s=$start/64; window_s=$n/64; hz=$hz; power=($re*$re+$im*$im)/($n*$n) }
                }
            }
        }
    }
)
$survey | Export-Csv -Encoding UTF8 -LiteralPath (Join-Path $OutputDirectory 'discovery-sweep.csv')
if ($survey.Count -ne 216) { throw 'Unexpected sweep size' }
foreach ($pair in @(@('survey-a',8),@('survey-b',20))) {
    $winner = $survey | Where-Object { $_.clip_id -eq $pair[0] -and $_.start_s -eq 0 -and $_.window_s -eq 1 } |
        Sort-Object power -Descending | Select-Object -First 1
    if ($winner.hz -ne $pair[1]) { throw 'Spectral sweep did not recover the fixture tone' }
}

# Teaching choice: the bands and margins are specified by the fixture.
# The known-low calibration clips set only the level baseline.
$rmsCeiling = ($groups | Where-Object { $_.Name -like 'cal-*' } |
    ForEach-Object { (View $_.Group 0 64).rms } | Measure-Object -Maximum).Maximum
$results = @(
    foreach ($g in $groups | Where-Object { $_.Name -like 'eval-*' }) {
        $short = View $g.Group 0 64
        $fast = Call $short
        $slow = Call (View $g.Group 64 192) # evidence available only at 4 s
        $look = ($fast -eq 'unknown')
        $reflection = if ($look) { $slow } else { $fast }
        $persistence = if ($fast -eq 'high') {
            $next = Call (View $g.Group 64 64) # one additional second
            if ($next -eq 'high') { 'high' }
            elseif ($next -eq 'low') { 'not sustained' }
            else { 'unknown' }
        } else { $fast }
        [pscustomobject]@{
            id=$g.Name; rms=[Math]::Round($short.rms,3)
            rms_novel=($short.rms -gt $rmsCeiling)
            fixed_1s=$fast; alternate_next_3s=$slow
            gated_second_look=$reflection; extra_look=[int]$look
            gated_decision_s=$(if ($look) { 4 } else { 1 })
            confirm_high_next_1s=$persistence
        }
    }
)
# Reveal fixture names only after all decisions are made.
foreach ($r in $results) {
    $r | Add-Member NoteProperty scenario $caseNames[[int]($r.id -replace '^eval-')]
}
$results | Select-Object scenario,rms,rms_novel,fixed_1s,alternate_next_3s,gated_second_look,extra_look,gated_decision_s,confirm_high_next_1s |
    Export-Csv -Encoding UTF8 -LiteralPath (Join-Path $OutputDirectory 'replay-results.csv')
$results | Format-Table scenario,rms,rms_novel,fixed_1s,alternate_next_3s,gated_second_look,confirm_high_next_1s -AutoSize
$extra = ($results | Measure-Object -Property extra_look -Sum).Sum
"Extra looks: gated $extra / always $($results.Count)."
$expected = @{
    'stable-low'=@('low','low'); 'stable-high'=@('high','high')
    'brief-burst'=@('high','not sustained'); 'mixed-to-high'=@('high','unknown')
    'mixed-throughout'=@('unknown','unknown'); 'missing-tail'=@('unknown','unknown')
}
foreach ($r in $results) {
    $e = $expected[$r.scenario]
    if ($r.gated_second_look -ne $e[0] -or $r.confirm_high_next_1s -ne $e[1] -or $r.rms_novel) {
        throw "Unexpected result for $($r.scenario)"
    }
}
if ($extra -ne 3) { throw 'Unexpected extra-look count' }
'Fixture checks passed.'

# Independent toy recall: same ambiguous reading, two verified modes.
# Compare no memory, immutable lookup, and bounded read-back of verification.
$memory = @{}
$factory = @{ A='low'; B='high' }
$cases2 = @(
    @{ name='first A'; mode='A'; verified='low' },
    @{ name='first B'; mode='B'; verified='high' },
    @{ name='return to A'; mode='A'; verified=$null },
    @{ name='A changed before verification'; mode='A'; verified='high' },
    @{ name='A after verification'; mode='A'; verified=$null },
    @{ name='return to B after expiry'; mode='B'; verified=$null }
)
$memoryRows = @(for ($i=0; $i -lt $cases2.Count; $i++) {
    $c = $cases2[$i]
    $entry = $memory[$c.mode]
    $call = if ($null -ne $entry -and ($i-$entry.step) -le 3) { $entry.value } else { 'unknown' }
    [pscustomobject]@{ scenario=$c.name; no_memory='unknown'; fixed_lookup=$factory[$c.mode]; bounded_recall=$call; verified_after_call=$c.verified }
    if ($c.verified) { $memory[$c.mode] = @{ value=$c.verified; step=$i } }
})
$memoryRows | Export-Csv -Encoding UTF8 -LiteralPath (Join-Path $OutputDirectory 'memory-replay.csv')
if (($memoryRows.bounded_recall -join ',') -ne 'unknown,unknown,low,low,high,unknown') { throw 'Unexpected memory replay' }
"Discovery sweep: $($survey.Count) views. Memory replay: $($memoryRows.Count) decisions. All checks passed."

