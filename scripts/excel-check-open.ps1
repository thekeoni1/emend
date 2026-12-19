# emend Excel check: open every row of the list through Excel
# (specs/0016-new-workbook-and-sheets.md, "The carried items" and decision 5,
# with the planning rulings during P1, 2 to 6; specs/0015-open-checks.md,
# Excel rulings 1 and 2).
#
# Runs on the machine with Excel, from the staged directory that holds it:
# the list beside it as excel-check-list.txt (scripts/excel-check-list.py),
# and every file the list names at files\<source>\<file>, the list's forward
# slashes read as backslashes. Every path is built from the script's own
# directory; the script names no other.
#
# Every row, in the list's order (corpus, fixture and input), is opened
# through COM with Excel visible and alerts on, so a repair prompt stops the
# run at that file; read-only with links not updated; and closed without
# saving. result is pass when the open returned and fail when it threw, with
# Excel's message in the message column. For a corpus row, the value at each
# non-empty reference (ref1 to ref3) on the first worksheet
# (Worksheets.Item(1): chart sheets excluded, hidden sheets included) is read
# from Value2 into seen1 to seen3: a whole-number double without decimals,
# another double in the invariant culture, an error value as the cell's text.
# A read that throws on a workbook that opened writes read-error in that seen
# column, keeps result pass and puts the exception text in message. A close
# that throws writes close-error and its text in message, keeps result, and
# the run goes on to the next row, so a results file is always written
# (specs/0016, "Planning verification and rulings on P1", ruling 3); a
# close-error after a read-error is appended to message after "; ", never
# replacing it (the same spec, "Planning verification and rulings on P2",
# ruling 2).
#
# Writes open-results.txt beside the script, tab-separated ASCII, with the
# columns source, id_or_test, label, result, seen1, seen2, seen3, message; a
# row is unique by the first three. Tabs, carriage returns and line feeds in
# any value are replaced by spaces. An open-results.txt already there stops
# the script before Excel starts.
#
# Run it with Excel closed:
#   powershell -ExecutionPolicy Bypass -File .\excel-check-open.ps1

# Change 1 (specs/0058-excel-check-and-release-0-2-0.md, "The set, the scripts
# and the stage (P2)", the brief's points 4 and 5, planning's ruling C 3): two
# modes beside the one above, chosen with -Mode. With no -Mode, or -Mode open,
# the script runs as above, unchanged.
#
#   powershell -ExecutionPolicy Bypass -File .\excel-check-open.ps1 -Mode read
#   powershell -ExecutionPolicy Bypass -File .\excel-check-open.ps1 -Mode excel
#
# Both read manifest.tsv beside the script, the generated set's, one line per
# item: case, input, output, edit, built, sheet, kind, item. They hold no case
# of their own. Consecutive lines with the same input, output and edit are one
# workbook: it is opened once (visible, alerts on, read-only, links not
# updated), so a repair prompt stops the run at that file as the template
# says; every line of it is read; it is closed without saving. Nothing is ever
# saved.
#
# - read: opens files\output\<output>, emend's output, and reads each item.
# - excel: opens files\input\<input>, makes the line's edit through Excel with
#   alerts off for the edit alone (a sheet deletion asks otherwise), alerts on
#   again, then reads each item. The edits: rename:<old>:<new>,
#   remove:<sheet>, insert-rows:<sheet>:<row>:<count>, delete-rows,
#   insert-columns:<sheet>:<column number>:<count>, delete-columns; fit and
#   none make no edit here (a width line fits its own column, below).
#
# The kinds, each read on the line's sheet: cell (the cell's Formula and the
# Text it shows), name (the defined name's RefersTo), rule (the sheet's
# conditional format at that 1-based index: Formula1, and AppliesTo's address
# as the value), validation (the cell's validation Formula1, and the address
# of every cell of the sheet with a validation as the value), link (the
# cell's first hyperlink's SubAddress), series (<chart>:<series>, 1-based: the
# series' Formula), width (the column's ColumnWidth as stored; in excel mode
# the column is then fitted by Excel's AutoFit and its ColumnWidth read
# again). Before a sheet's lines are read, the sheet is activated and A1
# selected, so a relative rule formula reads from A1 in both modes.
#
# Writes results-read.txt or results-excel.txt beside the script,
# tab-separated ASCII: case, file, sheet, kind, item, text, shown, stored,
# fitted, message. A read that throws writes read-error in text and the
# exception's text in message; a file that does not open writes open-error on
# each of its lines. Tabs, carriage returns and line feeds in any value are
# replaced by spaces. A results file already there stops the script before
# Excel starts.
#
# Change 2 (specs/0066-excel-check-and-release-0-3-0.md, "The set, the scripts
# and the stage (P2)" and planning's ruling C 5 to C 7): two modes for the set
# of Milestone 11, beside the three above, which keep their behaviour.
#
#   powershell -ExecutionPolicy Bypass -File .\excel-check-open.ps1 -Mode read11
#   powershell -ExecutionPolicy Bypass -File .\excel-check-open.ps1 -Mode excel11
#
# Both read manifest.tsv beside the script, whose first line must be
# "# set m11" (the older modes do not take it, and these take no other), then
# the columns case, file, group, built, sheet, cell, edits; and edits.tsv:
# file, sheet, cell, kind, value. Consecutive lines with the same file are one
# workbook, opened once, visible, alerts on, read-only, links not updated, and
# closed without saving. Nothing is ever saved.
#
# Before the first file a blank workbook is added and machine-<mode>.txt
# written (one file a mode, so the second mode keeps the first's; D 3):
# Application.Version, Build and OperatingSystem, the Windows culture and
# system locale, Excel's decimal and list separators, Iteration and the
# calculation mode found. Each line is read on its own: one that fails holds
# "failed: " and the error's text, and the script goes on. If Iteration is on,
# or cannot be read, the script stops there (C 5).
#
# In these two modes any error that ends the script quits Excel first (D 3).
#
# - read11: Calculation is set to manual, then each output, files\output\<file>,
#   is opened and its listed cells read once (phase read): what Excel holds for
#   emend's output before it calculates. Recorded, gates nothing (C 7).
# - excel11: Calculation is set to automatic, then each input,
#   files\input\<file>, is opened and calculated in full (CalculateFullRebuild).
#   A file with edits (the manifest's edits column yes) is read (phase pre),
#   its edits made in edits.tsv's order, Excel's own calculation run
#   (Calculate), and read again (phase post); any other file is read once
#   (phase post). An edit of kind n sets Value2 to the number, b to the
#   boolean, f sets Formula (which keeps the older, implicit intersection
#   reading, ruling A 7); a text edit (s) is not made by this script and is an
#   edit-error.
#
# A file of the group cycle (a cycle case in a file of its own, ruling A 4) is
# opened and calculated with alerts off (C 6), and each sheet's
# CircularReference address is written to cycles-<mode>.txt (file, sheet,
# address; empty when Excel reports none). A warning that still shows is
# answered by the maintainer and recorded by eye in the checklist. A file of
# the group prompt (R82, R83: the case is a prompt) opens with alerts on, as
# every other file does (D 2).
#
# Each listed cell is read through Value2 (the value and its kind: n, s, b, e,
# empty), Formula, Formula2, HasArray and HasSpill (empty where the Excel has
# no such property). A number is written ToString("G17") in the invariant
# culture; an error by the low 16 bits of Value2's integer (2000 #NULL!, 2007
# #DIV/0!, 2015 #VALUE!, 2023 #REF!, 2029 #NAME?, 2036 #NUM!, 2042 #N/A, 2043
# #GETTING_DATA, 2045 #SPILL!, 2046 #CONNECT!, 2047 #BLOCKED!, 2048 #UNKNOWN!,
# 2049 #FIELD!, 2050 #CALC!; another as code:<number>); a text with \\ for a
# backslash and \uXXXX for each UTF-16 unit outside printable ASCII.
#
# Writes results-read11.txt or results-excel11.txt beside the script,
# tab-separated ASCII: case, file, sheet, cell, phase, kind, value, formula,
# formula2, hasarray, hasspill, message. A read that throws writes read-error
# in kind and the exception's text in message; a file that does not open
# writes open-error on each of its lines. A results file already there stops
# the script before Excel starts.
#
# The repair retry (specs/0066 ruling G 8, the design note's item c): in
# read11 and excel11, when a file does not open, the opener keeps the
# message, sets DisplayAlerts off, and opens it once more with CorruptLoad 1
# (xlRepairFile, Workbooks.Open's 15th argument), then sets DisplayAlerts
# back. A file the retry opens is read as any other, and each of its lines
# carries the message "repaired; first: " and the first open's message; a
# case cell left with no formula is one Excel removed. A file the retry
# does not open writes open-error on each of its lines, with the message
# the first open's message, "; repair: " and the retry's.
#
# Change 3 (specs/0071-excel-check-and-release-0-4-0.md, "The tool and the
# set (P1)" and planning's ruling A 3): a mode for the reference cases of
# Milestone 12, beside the five above, which keep their behaviour. The
# functions the m11 modes define (Escape, Unescape, Kind-Value, Prop,
# Machine-Line, with $inv and $errors) are defined in a block of their own
# before those modes, their text unchanged, so the new mode calls them too.
#
#   powershell -ExecutionPolicy Bypass -File .\excel-check-open.ps1 -Mode cases12
#
# It reads manifest.tsv beside the script, whose first line must be
# "# set m12", then the columns case, file, row (calc-survey
# --cases-manifest). Consecutive lines with the same file are one workbook,
# files\<file>, opened once, visible, alerts on, read-only, links not
# updated, with the repair retry above; calculated in full
# (CalculateFullRebuild) with Calculation automatic; closed without saving.
# Nothing is ever saved. For each line it reads A<row> (the case's id) and
# B<row> (the case's formula cell) on the first worksheet.
#
# Before the first file it writes machine-cases12.txt with the m11 lines,
# the mode and started_utc; after the last it adds ended_utc, so a run
# that crosses midnight shows (ruling A 4). If Iteration is on, or cannot
# be read, the script stops there. Any error that ends the script quits
# Excel first.
#
# Writes results-cases12.txt beside the script, tab-separated ASCII: case,
# file, row, id_read (A's value), kind and value (B's Value2 as in m11: a
# number ToString("G17") in the invariant culture, an error by its name, a
# text escaped), formula, formula2, hasarray, hasspill, message (the
# repair's or the calculation's message). A read that throws writes
# read-error in kind; a file that does not open writes open-error on each
# of its lines. A results or machine file already there stops the script
# before Excel starts.
param([ValidateSet("open", "read", "excel", "read11", "excel11", "cases12")][string]$Mode = "open")

# The functions the m11 modes and cases12 share (change 3), their text
# as change 2 wrote it.
if ($Mode -in "read11", "excel11", "cases12") {
  $inv = [Globalization.CultureInfo]::InvariantCulture

  function Escape([string]$t) {
    $b = New-Object System.Text.StringBuilder
    foreach ($c in $t.ToCharArray()) {
      $u = [int]$c
      if ($c -eq [char]92) { [void]$b.Append("\\") }
      elseif ($u -ge 32 -and $u -le 126) { [void]$b.Append($c) }
      else { [void]$b.Append(("\u{0:X4}" -f $u)) }
    }
    return $b.ToString()
  }

  function Unescape([string]$t) {
    $b = New-Object System.Text.StringBuilder
    $k = 0
    while ($k -lt $t.Length) {
      if ($t[$k] -eq [char]92 -and $k + 1 -lt $t.Length -and $t[$k + 1] -eq [char]92) {
        [void]$b.Append([char]92); $k += 2
      } elseif ($t[$k] -eq [char]92 -and $k + 5 -lt $t.Length -and $t[$k + 1] -eq "u") {
        [void]$b.Append([char][Convert]::ToInt32($t.Substring($k + 2, 4), 16)); $k += 6
      } else { [void]$b.Append($t[$k]); $k += 1 }
    }
    return $b.ToString()
  }

  $errors = @{ 2000 = "#NULL!"; 2007 = "#DIV/0!"; 2015 = "#VALUE!"; 2023 = "#REF!";
    2029 = "#NAME?"; 2036 = "#NUM!"; 2042 = "#N/A"; 2043 = "#GETTING_DATA";
    2045 = "#SPILL!"; 2046 = "#CONNECT!"; 2047 = "#BLOCKED!"; 2048 = "#UNKNOWN!";
    2049 = "#FIELD!"; 2050 = "#CALC!" }

  # (kind, value) of a cell's Value2.
  function Kind-Value($v) {
    if ($null -eq $v) { return @("empty", "") }
    if ($v -is [double]) { return @("n", $v.ToString("G17", $inv)) }
    if ($v -is [bool]) { if ($v) { return @("b", "TRUE") } else { return @("b", "FALSE") } }
    if ($v -is [int]) {
      $code = $v -band 0xFFFF
      if ($errors.ContainsKey($code)) { return @("e", $errors[$code]) }
      return @("e", ("code:" + $code))
    }
    return @("s", (Escape ([string]$v)))
  }

  function Prop($cell, [string]$name) {
    try { return [string]$cell.$name } catch { return "" }
  }

  # One machine line: its name and the value its block reads, or the failure.
  function Machine-Line([string]$name, [scriptblock]$get) {
    try { return ($name + "`t" + (Escape ([string](& $get)))) }
    catch { return ($name + "`tfailed: " + (Escape $_.Exception.Message)) }
  }
}

if ($Mode -in "read11", "excel11") {
  $here = $PSScriptRoot
  $manifest = Join-Path $here "manifest.tsv"
  $editsPath = Join-Path $here "edits.tsv"
  $results = Join-Path $here ("results-" + $Mode + ".txt")
  $cycles = Join-Path $here ("cycles-" + $Mode + ".txt")
  $machine = Join-Path $here ("machine-" + $Mode + ".txt")
  foreach ($p in @($results, $cycles, $machine)) {
    if (Test-Path -LiteralPath $p) {
      Write-Host ((Split-Path -Leaf $p) + " is already there; move it away and run again")
      exit 1
    }
  }
  foreach ($p in @($manifest, $editsPath)) {
    if (-not (Test-Path -LiteralPath $p)) {
      Write-Host ((Split-Path -Leaf $p) + " is not beside the script")
      exit 1
    }
  }
  $text = @(Get-Content -LiteralPath $manifest)
  if ($text.Count -lt 2 -or $text[0] -ne "# set m11") {
    Write-Host "manifest.tsv is not the set of Milestone 11 (no first line # set m11)"
    exit 1
  }
  $lines = @($text | Select-Object -Skip 1 | ConvertFrom-Csv -Delimiter "`t")
  $edits = @(Import-Csv -Delimiter "`t" -LiteralPath $editsPath)
  $ErrorActionPreference = "Stop"
  $excel = $null
  try {
  $excel = New-Object -ComObject Excel.Application
  $excel.Visible = $true
  $excel.DisplayAlerts = $true
  $blank = $excel.Workbooks.Add()
  $m = @()
  $m += Machine-Line "version" { $excel.Version }
  $m += Machine-Line "build" { $excel.Build }
  $m += Machine-Line "os" { $excel.OperatingSystem }
  $m += Machine-Line "culture" { (Get-Culture).Name }
  $m += Machine-Line "system_locale" { (Get-WinSystemLocale).Name }
  $m += Machine-Line "decimal_separator" { $excel.International(3) }
  $m += Machine-Line "list_separator" { $excel.International(5) }
  $m += Machine-Line "iteration" { $excel.Iteration }
  $m += Machine-Line "calculation_found" { $excel.Calculation }
  $m += "mode`t" + $Mode
  $m | Set-Content -Encoding ASCII -LiteralPath $machine
  $iteration = $null
  try { $iteration = [bool]$excel.Iteration } catch { $iteration = $null }
  if ($iteration -ne $false) {
    Write-Host ("Excel's iteration setting is on or cannot be read: stopped before the first file (" + (Split-Path -Leaf $machine) + " written)")
    $blank.Close($false)
    $excel.Quit()
    exit 1
  }
  if ($Mode -eq "read11") { $excel.Calculation = -4135 } else { $excel.Calculation = -4105 }

  $out = @("case`tfile`tsheet`tcell`tphase`tkind`tvalue`tformula`tformula2`thasarray`thasspill`tmessage")
  $cyc = @("file`tsheet`taddress")

  function Read-Lines($wb, $group, [string]$phase, [string]$message) {
    $rows = @()
    foreach ($line in $group) {
      try {
        $c = $wb.Worksheets.Item($line.sheet).Range($line.cell)
        $kv = Kind-Value $c.Value2
        $rows += "$($line.case)`t$($line.file)`t$($line.sheet)`t$($line.cell)`t$phase`t$($kv[0])`t$($kv[1])`t$(Escape (Prop $c 'Formula'))`t$(Escape (Prop $c 'Formula2'))`t$(Prop $c 'HasArray')`t$(Prop $c 'HasSpill')`t$message"
      } catch {
        $e = Escape $_.Exception.Message
        if ($message) { $e = $message + "; " + $e }
        $rows += "$($line.case)`t$($line.file)`t$($line.sheet)`t$($line.cell)`t$phase`tread-error`t`t`t`t`t`t$e"
      }
    }
    return $rows
  }

  $i = 0
  while ($i -lt $lines.Count) {
    $head = $lines[$i]
    $j = $i
    while ($j -lt $lines.Count -and $lines[$j].file -eq $head.file) { $j += 1 }
    $group = @($lines[$i..($j - 1)])
    $sub = if ($Mode -eq "read11") { "files\output" } else { "files\input" }
    $file = Join-Path $here (Join-Path $sub $head.file)
    $cycle = $head.group -eq "cycle"
    if ($cycle) { $excel.DisplayAlerts = $false }
    $wb = $null
    $opened = ""
    $repaired = ""
    try { $wb = $excel.Workbooks.Open($file, 0, $true) } catch { $opened = Escape $_.Exception.Message }
    if ($null -eq $wb) {
      $alerts = $excel.DisplayAlerts
      $excel.DisplayAlerts = $false
      $none = [Type]::Missing
      try {
        $wb = $excel.Workbooks.Open($file, 0, $true, $none, $none, $none, $none, $none, $none, $none, $none, $none, $none, $none, 1)
        $repaired = "repaired; first: " + $opened
      } catch {
        $opened = $opened + "; repair: " + (Escape $_.Exception.Message)
      }
      $excel.DisplayAlerts = $alerts
    }
    if ($null -eq $wb) {
      foreach ($line in $group) {
        $out += "$($line.case)`t$($line.file)`t$($line.sheet)`t$($line.cell)`t-`topen-error`t`t`t`t`t`t$opened"
      }
    } elseif ($Mode -eq "read11") {
      $out += Read-Lines $wb $group "read" $repaired
    } else {
      $calc = $repaired
      try { $excel.CalculateFullRebuild() } catch {
        $x = "calculate-error: " + (Escape $_.Exception.Message)
        if ($calc) { $calc = $calc + "; " + $x } else { $calc = $x }
      }
      if ($head.edits -eq "yes") {
        $out += Read-Lines $wb $group "pre" $calc
        $edited = $calc
        foreach ($e in @($edits | Where-Object { $_.file -eq $head.file })) {
          try {
            $c = $wb.Worksheets.Item($e.sheet).Range($e.cell)
            switch ($e.kind) {
              "n" { $c.Value2 = [double]::Parse($e.value, $inv) }
              "b" { $c.Value2 = ($e.value -eq "TRUE") }
              "f" { $c.Formula = (Unescape $e.value) }
              default { throw ("an edit kind the opener does not make: " + $e.kind) }
            }
          } catch {
            $x = "edit-error: " + (Escape $_.Exception.Message)
            if ($edited) { $edited = $edited + "; " + $x } else { $edited = $x }
          }
        }
        try { $excel.Calculate() } catch {
          $x = "calculate-error: " + (Escape $_.Exception.Message)
          if ($edited) { $edited = $edited + "; " + $x } else { $edited = $x }
        }
        $out += Read-Lines $wb $group "post" $edited
      } else {
        $out += Read-Lines $wb $group "post" $calc
      }
    }
    if ($null -ne $wb -and $cycle) {
      foreach ($ws in $wb.Worksheets) {
        $a = ""
        try { $r = $ws.CircularReference; if ($null -ne $r) { $a = $r.Address($false, $false) } } catch { $a = "read-error" }
        $cyc += "$($head.file)`t$($ws.Name)`t$a"
      }
    }
    if ($null -ne $wb) {
      try { $wb.Close($false) } catch { Write-Host ("close-error: " + (Escape $_.Exception.Message)) }
    }
    if ($cycle) { $excel.DisplayAlerts = $true }
    Write-Host "$j of $($lines.Count) lines: $($head.file)"
    $i = $j
  }
  $blank.Close($false)
  $excel.Quit()
  } catch {
    Write-Host ("error, the run ends: " + (Escape $_.Exception.Message))
    if ($null -ne $excel) { try { $excel.Quit() } catch { } }
    exit 1
  }
  $out | Set-Content -Encoding ASCII -LiteralPath $results
  $cyc | Set-Content -Encoding ASCII -LiteralPath $cycles
  Write-Host ("wrote results-" + $Mode + ".txt: " + ($out.Count - 1) + " lines")
  exit 0
}

if ($Mode -eq "cases12") {
  $here = $PSScriptRoot
  $manifest = Join-Path $here "manifest.tsv"
  $results = Join-Path $here "results-cases12.txt"
  $machine = Join-Path $here "machine-cases12.txt"
  foreach ($p in @($results, $machine)) {
    if (Test-Path -LiteralPath $p) {
      Write-Host ((Split-Path -Leaf $p) + " is already there; move it away and run again")
      exit 1
    }
  }
  if (-not (Test-Path -LiteralPath $manifest)) {
    Write-Host "manifest.tsv is not beside the script"
    exit 1
  }
  $text = @(Get-Content -LiteralPath $manifest)
  if ($text.Count -lt 2 -or $text[0] -ne "# set m12") {
    Write-Host "manifest.tsv is not the set of Milestone 12 (no first line # set m12)"
    exit 1
  }
  $lines = @($text | Select-Object -Skip 1 | ConvertFrom-Csv -Delimiter "`t")

  $ErrorActionPreference = "Stop"
  $excel = $null
  try {
  $excel = New-Object -ComObject Excel.Application
  $excel.Visible = $true
  $excel.DisplayAlerts = $true
  $blank = $excel.Workbooks.Add()
  $m = @()
  $m += Machine-Line "version" { $excel.Version }
  $m += Machine-Line "build" { $excel.Build }
  $m += Machine-Line "os" { $excel.OperatingSystem }
  $m += Machine-Line "culture" { (Get-Culture).Name }
  $m += Machine-Line "system_locale" { (Get-WinSystemLocale).Name }
  $m += Machine-Line "decimal_separator" { $excel.International(3) }
  $m += Machine-Line "list_separator" { $excel.International(5) }
  $m += Machine-Line "iteration" { $excel.Iteration }
  $m += Machine-Line "calculation_found" { $excel.Calculation }
  $m += "mode`t" + $Mode
  $m += Machine-Line "started_utc" { [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ", $inv) }
  $m | Set-Content -Encoding ASCII -LiteralPath $machine
  $iteration = $null
  try { $iteration = [bool]$excel.Iteration } catch { $iteration = $null }
  if ($iteration -ne $false) {
    Write-Host ("Excel's iteration setting is on or cannot be read: stopped before the first file (" + (Split-Path -Leaf $machine) + " written)")
    $blank.Close($false)
    $excel.Quit()
    exit 1
  }
  $excel.Calculation = -4105

  $out = @("case`tfile`trow`tid_read`tkind`tvalue`tformula`tformula2`thasarray`thasspill`tmessage")
  $i = 0
  while ($i -lt $lines.Count) {
    $head = $lines[$i]
    $j = $i
    while ($j -lt $lines.Count -and $lines[$j].file -eq $head.file) { $j += 1 }
    $group = @($lines[$i..($j - 1)])
    $file = Join-Path $here (Join-Path "files" $head.file)
    $wb = $null
    $opened = ""
    $repaired = ""
    try { $wb = $excel.Workbooks.Open($file, 0, $true) } catch { $opened = Escape $_.Exception.Message }
    if ($null -eq $wb) {
      $alerts = $excel.DisplayAlerts
      $excel.DisplayAlerts = $false
      $none = [Type]::Missing
      try {
        $wb = $excel.Workbooks.Open($file, 0, $true, $none, $none, $none, $none, $none, $none, $none, $none, $none, $none, $none, 1)
        $repaired = "repaired; first: " + $opened
      } catch {
        $opened = $opened + "; repair: " + (Escape $_.Exception.Message)
      }
      $excel.DisplayAlerts = $alerts
    }
    if ($null -eq $wb) {
      foreach ($line in $group) {
        $out += "$($line.case)`t$($line.file)`t$($line.row)`t`topen-error`t`t`t`t`t`t$opened"
      }
    } else {
      $calc = $repaired
      try { $excel.CalculateFullRebuild() } catch {
        $x = "calculate-error: " + (Escape $_.Exception.Message)
        if ($calc) { $calc = $calc + "; " + $x } else { $calc = $x }
      }
      $sheet = $wb.Worksheets.Item(1)
      foreach ($line in $group) {
        try {
          $id = (Kind-Value $sheet.Range("A" + $line.row).Value2)[1]
          $c = $sheet.Range("B" + $line.row)
          $kv = Kind-Value $c.Value2
          $out += "$($line.case)`t$($line.file)`t$($line.row)`t$id`t$($kv[0])`t$($kv[1])`t$(Escape (Prop $c 'Formula'))`t$(Escape (Prop $c 'Formula2'))`t$(Prop $c 'HasArray')`t$(Prop $c 'HasSpill')`t$calc"
        } catch {
          $e = Escape $_.Exception.Message
          if ($calc) { $e = $calc + "; " + $e }
          $out += "$($line.case)`t$($line.file)`t$($line.row)`t`tread-error`t`t`t`t`t`t$e"
        }
      }
      try { $wb.Close($false) } catch { Write-Host ("close-error: " + (Escape $_.Exception.Message)) }
    }
    Write-Host "$j of $($lines.Count) lines: $($head.file)"
    $i = $j
  }
  $blank.Close($false)
  $excel.Quit()
  } catch {
    Write-Host ("error, the run ends: " + (Escape $_.Exception.Message))
    if ($null -ne $excel) { try { $excel.Quit() } catch { } }
    exit 1
  }
  Machine-Line "ended_utc" { [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ", $inv) } | Add-Content -Encoding ASCII -LiteralPath $machine
  $out | Set-Content -Encoding ASCII -LiteralPath $results
  Write-Host ("wrote results-cases12.txt: " + ($out.Count - 1) + " lines")
  exit 0
}

if ($Mode -ne "open") {
  $here = $PSScriptRoot
  $manifest = Join-Path $here "manifest.tsv"
  $results = Join-Path $here ("results-" + $Mode + ".txt")
  if (Test-Path -LiteralPath $results) {
    Write-Host ("results-" + $Mode + ".txt is already there; move it away and run again")
    exit 1
  }
  if (-not (Test-Path -LiteralPath $manifest)) {
    Write-Host "manifest.tsv is not beside the script"
    exit 1
  }
  if ((Get-Content -LiteralPath $manifest -TotalCount 1) -eq "# set m11") {
    Write-Host "manifest.tsv is the set of Milestone 11: run -Mode read11 or -Mode excel11"
    exit 1
  }
  $lines = @(Import-Csv -Delimiter "`t" -LiteralPath $manifest)
  $inv = [Globalization.CultureInfo]::InvariantCulture

  function Flat($v) {
    if ($null -eq $v) { return "" }
    if ($v -is [double]) { return $v.ToString("R", $inv) }
    return ([string]$v -replace "[`t`r`n]", " ")
  }

  function Make-Edit($wb, [string]$edit) {
    $p = $edit.Split(":")
    switch ($p[0]) {
      "rename" { $wb.Worksheets.Item($p[1]).Name = $p[2] }
      "remove" { $wb.Worksheets.Item($p[1]).Delete() | Out-Null }
      { $_ -in "insert-rows", "delete-rows" } {
        $ws = $wb.Worksheets.Item($p[1])
        $first = [int]$p[2]
        $last = $first + [int]$p[3] - 1
        $rows = $ws.Range(("{0}:{1}" -f $first, $last)).EntireRow
        if ($p[0] -eq "insert-rows") { $rows.Insert() | Out-Null } else { $rows.Delete() | Out-Null }
      }
      { $_ -in "insert-columns", "delete-columns" } {
        $ws = $wb.Worksheets.Item($p[1])
        $first = [int]$p[2]
        $last = $first + [int]$p[3] - 1
        $cols = $ws.Range($ws.Cells.Item(1, $first), $ws.Cells.Item(1, $last)).EntireColumn
        if ($p[0] -eq "insert-columns") { $cols.Insert() | Out-Null } else { $cols.Delete() | Out-Null }
      }
      { $_ -in "fit", "none" } { }
      default { throw ("an edit the opener does not know: " + $p[0]) }
    }
  }

  # (text, shown, stored, fitted) for one line.
  function Read-Item($wb, $line) {
    $ws = $wb.Worksheets.Item($line.sheet)
    $item = $line.item
    switch ($line.kind) {
      "cell" {
        $c = $ws.Range($item)
        return @((Flat $c.Formula), (Flat $c.Text), "", "")
      }
      "name" { return @((Flat $wb.Names.Item($item).RefersTo), "", "", "") }
      "rule" {
        $fc = $ws.Cells.FormatConditions.Item([int]$item)
        return @((Flat $fc.Formula1), (Flat $fc.AppliesTo.Address($false, $false)), "", "")
      }
      "validation" {
        $all = $ws.Cells.SpecialCells(-4174).Address($false, $false)
        return @((Flat $ws.Range($item).Validation.Formula1), (Flat $all), "", "")
      }
      "link" { return @((Flat $ws.Range($item).Hyperlinks.Item(1).SubAddress), "", "", "") }
      "series" {
        $at = $item.Split(":")
        $s = $ws.ChartObjects([int]$at[0]).Chart.SeriesCollection([int]$at[1])
        return @((Flat $s.Formula), "", "", "")
      }
      "width" {
        $col = $ws.Range($item + "1").EntireColumn
        $stored = Flat ([double]$col.ColumnWidth)
        $fitted = ""
        if ($Mode -eq "excel") {
          $col.AutoFit() | Out-Null
          $fitted = Flat ([double]$col.ColumnWidth)
        }
        return @("", "", $stored, $fitted)
      }
      default { throw ("a kind the opener does not know: " + $line.kind) }
    }
  }

  $excel = New-Object -ComObject Excel.Application
  $excel.Visible = $true
  $excel.DisplayAlerts = $true
  $out = @("case`tfile`tsheet`tkind`titem`ttext`tshown`tstored`tfitted`tmessage")
  $i = 0
  while ($i -lt $lines.Count) {
    $head = $lines[$i]
    $j = $i
    while ($j -lt $lines.Count -and $lines[$j].input -eq $head.input -and
           $lines[$j].output -eq $head.output -and $lines[$j].edit -eq $head.edit) { $j += 1 }
    if ($Mode -eq "read") { $file = Join-Path $here (Join-Path "files\output" $head.output) }
    else { $file = Join-Path $here (Join-Path "files\input" $head.input) }
    $shown = if ($Mode -eq "read") { $head.output } else { $head.input }
    $wb = $null
    $opened = ""
    try { $wb = $excel.Workbooks.Open($file, 0, $true) } catch { $opened = Flat $_.Exception.Message }
    $edited = ""
    if ($null -ne $wb -and $Mode -eq "excel") {
      $excel.DisplayAlerts = $false
      try { Make-Edit $wb $head.edit } catch { $edited = "edit-error: " + (Flat $_.Exception.Message) }
      $excel.DisplayAlerts = $true
    }
    $active = ""
    for ($k = $i; $k -lt $j; $k++) {
      $line = $lines[$k]
      $v = @("", "", "", "")
      $message = $edited
      if ($null -eq $wb) {
        $v[0] = "open-error"
        $message = $opened
      } else {
        try {
          if ($active -ne $line.sheet) {
            $ws = $wb.Worksheets.Item($line.sheet)
            $ws.Activate() | Out-Null
            $ws.Range("A1").Select() | Out-Null
            $active = $line.sheet
          }
          $v = Read-Item $wb $line
        } catch {
          $v = @("read-error", "", "", "")
          $m = Flat $_.Exception.Message
          if ($message) { $message = $message + "; " + $m } else { $message = $m }
        }
      }
      $out += "$($line.case)`t$shown`t$($line.sheet)`t$($line.kind)`t$($line.item)`t$($v[0])`t$($v[1])`t$($v[2])`t$($v[3])`t$message"
    }
    if ($null -ne $wb) {
      try { $wb.Close($false) } catch { Write-Host ("close-error: " + (Flat $_.Exception.Message)) }
    }
    Write-Host "$j of $($lines.Count) lines: $shown"
    $i = $j
  }
  $excel.Quit()
  $out | Set-Content -Encoding ASCII -LiteralPath $results
  Write-Host ("wrote results-" + $Mode + ".txt: " + ($out.Count - 1) + " lines")
  exit 0
}

$root = $PSScriptRoot
$listPath = Join-Path $root "excel-check-list.txt"
$outPath = Join-Path $root "open-results.txt"
if (Test-Path -LiteralPath $outPath) {
  Write-Host "open-results.txt is already there; move it away and run again"
  exit 1
}
if (-not (Test-Path -LiteralPath $listPath)) {
  Write-Host "excel-check-list.txt is not beside the script"
  exit 1
}
$list = @(Import-Csv -Delimiter "`t" -LiteralPath $listPath)
$invariant = [Globalization.CultureInfo]::InvariantCulture

function Clean([string]$text) {
  return ($text -replace "[`t`r`n]", " ")
}

function Read-Value($sheet, [string]$ref) {
  $cell = $sheet.Range($ref)
  $value = $cell.Value2
  if ($null -eq $value) { return "" }
  if ($value -is [int]) { return Clean ([string]$cell.Text) }
  if ($value -is [double]) {
    if ([math]::Floor($value) -eq $value -and [math]::Abs($value) -lt 1e15) {
      return ([long]$value).ToString($invariant)
    }
    return $value.ToString("R", $invariant)
  }
  return Clean ([string]$value)
}

$excel = New-Object -ComObject Excel.Application
$excel.Visible = $true
$excel.DisplayAlerts = $true
$out = @("source`tid_or_test`tlabel`tresult`tseen1`tseen2`tseen3`tmessage")
$n = 0
foreach ($r in $list) {
  $n += 1
  $path = Join-Path $root (Join-Path "files" (Join-Path $r.source ($r.file -replace "/", "\")))
  $result = "pass"
  $seen = @("", "", "")
  $message = ""
  $wb = $null
  try {
    $wb = $excel.Workbooks.Open($path, 0, $true)
  } catch {
    $result = "fail"
    $message = Clean $_.Exception.Message
  }
  if ($null -ne $wb) {
    if ($r.source -eq "corpus") {
      $refs = @($r.ref1, $r.ref2, $r.ref3)
      for ($i = 0; $i -lt 3; $i++) {
        if ($refs[$i]) {
          try {
            $seen[$i] = Read-Value ($wb.Worksheets.Item(1)) $refs[$i]
          } catch {
            $seen[$i] = "read-error"
            $message = Clean $_.Exception.Message
          }
        }
      }
    }
    try {
      $wb.Close($false)
    } catch {
      $closed = "close-error: " + (Clean $_.Exception.Message)
      if ($message) { $message = $message + "; " + $closed } else { $message = $closed }
    }
  }
  $out += "$($r.source)`t$($r.id_or_test)`t$($r.label)`t$result`t$($seen[0])`t$($seen[1])`t$($seen[2])`t$message"
  Write-Host "$n of $($list.Count): $($r.source) $result"
}
$excel.Quit()
$out | Set-Content -Encoding ASCII -LiteralPath $outPath
Write-Host "wrote open-results.txt: $($list.Count) rows"
