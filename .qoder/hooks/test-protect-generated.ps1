# Regression test for protect-generated.ps1 — no API calls, no Credits spent.
# Run:  pwsh -NoProfile -ExecutionPolicy Bypass -File .qoder/hooks/test-protect-generated.ps1
# Contract: exit 2 = blocked (deny), exit 0 = allowed.
$hook = Join-Path $PSScriptRoot 'protect-generated.ps1'

$cases = @(
    @{ n = 'Write public/data.js';            want = 2; j = '{"tool_name":"Write","tool_input":{"file_path":"d:/LLM_models/Zhipu/shutcm-timetable-2026/public/data.js"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Write public/app.js';             want = 0; j = '{"tool_name":"Write","tool_input":{"file_path":"public/app.js"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'SearchReplace public\data.json';  want = 2; j = '{"tool_name":"SearchReplace","tool_input":{"file_path":"d:\\LLM_models\\Zhipu\\shutcm-timetable-2026\\public\\data.json"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Bash Add-Content public/data.js'; want = 2; j = '{"tool_name":"Bash","tool_input":{"command":"Add-Content public/data.js \"x\""},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Bash rm public/data.json';        want = 2; j = '{"tool_name":"Bash","tool_input":{"command":"rm -f public/data.json"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Bash build.py (regenerate)';      want = 0; j = '{"tool_name":"Bash","tool_input":{"command":"uv run python scripts/build.py"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Bash cat public/data.js (read)';  want = 0; j = '{"tool_name":"Bash","tool_input":{"command":"cat public/data.js"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Write .qoder/wiki/scripts.md';    want = 2; j = '{"tool_name":"Write","tool_input":{"file_path":".qoder/wiki/scripts.md"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Write .qoder/wiki/notes/x.md';    want = 0; j = '{"tool_name":"Write","tool_input":{"file_path":".qoder/wiki/notes/x.md"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Write .qoder/rules/repo-wiki.md'; want = 2; j = '{"tool_name":"Write","tool_input":{"file_path":".qoder/rules/repo-wiki.md"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Write scripts/build.py (source)'; want = 0; j = '{"tool_name":"Write","tool_input":{"file_path":"scripts/build.py"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'Write mypublic/data.js (decoy)';  want = 0; j = '{"tool_name":"Write","tool_input":{"file_path":"mypublic/data.js"},"hook_event_name":"PreToolUse"}' },
    @{ n = 'garbage stdin';                   want = 0; j = 'not json at all' }
)

$fail = 0
foreach ($c in $cases) {
    $tmp = New-TemporaryFile
    Set-Content -Path $tmp -Value $c.j -NoNewline -Encoding utf8
    Get-Content $tmp -Raw | & pwsh -NoProfile -ExecutionPolicy Bypass -File $hook 2>$null | Out-Null
    $code = $LASTEXITCODE
    Remove-Item $tmp -Force
    if ($code -ne $c.want) { $fail++ }
    "{0,-4} {1,-34} exit={2} want={3}" -f $(if ($code -eq $c.want) { 'PASS' } else { 'FAIL' }), $c.n, $code, $c.want
}
Write-Host "`nfailures: $fail / $($cases.Count)"
exit $(if ($fail -eq 0) { 0 } else { 1 })
