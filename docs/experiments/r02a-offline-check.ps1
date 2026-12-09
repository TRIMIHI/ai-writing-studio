# Development audit only. Never executes workflow code.
$ErrorActionPreference = 'Stop'
$draft = Get-Content -Raw (Join-Path $PSScriptRoot 'r02a-resolution.yml.draft')
$lines = $draft -split '\r?\n'
$start = [Array]::IndexOf($lines,'        run: |')
if ($start -lt 0) { throw 'Missing script' }
$script = ($lines[($start+1)..($lines.Length-1)] | ForEach-Object {
  if ($_ -eq '') { '' } elseif ($_.StartsWith('          ')) { $_.Substring(10) } else { throw 'Indentation' }
}) -join [Environment]::NewLine
$tokens = $null; $errors = $null
$null = [System.Management.Automation.Language.Parser]::ParseInput($script,[ref]$tokens,[ref]$errors)
if ($errors.Count) { throw ($errors | Out-String) }
if (!$draft.Contains('if: ${{ false }}') -or !$script.Contains("throw 'R02A NOT AUTHORIZED'")) { throw 'Interlock' }
Write-Output 'PASS PowerShell syntax and interlocks only'
