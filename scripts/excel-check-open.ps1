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
param([ValidateSet("open", "read", "excel")][string]$Mode = "open")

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
