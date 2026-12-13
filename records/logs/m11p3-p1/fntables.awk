# fntables.awk: from calc-survey --functions' output, the tables of the
# P1 record (specs/0063 ruling B 2). Reads only `total` lines; prints
# listed function names, keys and counts.
# Usage: awk -F'\t' -f fntables.awk functions.txt
BEGIN {
  n1 = split("IF IFERROR AND NOT TRUE FALSE NA ISNUMBER CHOOSE ABS MOD ROUND SUM AVERAGE MIN MAX COUNTA LARGE RANK SUBTOTAL SUMPRODUCT SUMIF SUMIFS COUNTIF COUNTIFS AVERAGEIF INDEX MATCH VLOOKUP ROW ROWS COLUMN OFFSET", first, " ")
  n2 = split("DATE DATEVALUE DAY EDATE EOMONTH MONTH NETWORKDAYS TODAY WEEKDAY YEAR LEFT LEN LOWER TEXT TRIM UPPER VALUE PMT SLOPE", four, " ")
  np = split("excel other absent", prod, " ")
}
$1 == "total" { t[$2] = $3 }
function cells(p, f) { return t["fn." p ".cells." f] + 0 }
function row(f, set,   p, line, any) {
  line = "| " f " | " set " |"
  any = 0
  for (p = 1; p <= np; p++) { line = line " " cells(prod[p], f) " |"; if (cells(prod[p], f)) any = 1 }
  print line " " (any ? "yes" : "no") " |"
}
function list(title, set, n, arr, p,   i, out, k) {
  out = ""; k = 0
  for (i = 1; i <= n; i++) if (cells(p, arr[i]) == 0) { out = out (k ? ", " : "") arr[i]; k++ }
  printf "- %s (%s): %d: %s\n", title, set, k, (k ? out : "none")
}
END {
  print "## The 52 by producer: formula cells that call each"
  print ""
  print "| function | set | excel | other | absent | called by a cell |"
  print "|---|---|---|---|---|---|"
  for (i = 1; i <= n1; i++) row(first[i], "first")
  for (i = 1; i <= n2; i++) row(four[i], "part 4")
  print ""
  for (p = 1; p <= np; p++) {
    c = 0; for (i = 1; i <= n1; i++) if (cells(prod[p], first[i])) c++
    d = 0; for (i = 1; i <= n2; i++) if (cells(prod[p], four[i])) d++
    printf "- %s: called %d (first set %d, part 4 %d); not called %d\n", prod[p], c + d, c, d, 52 - c - d
  }
  print ""
  print "## Called by cells of Excel-written workbooks"
  print ""
  print "| function | set | cells |"
  print "|---|---|---|"
  for (i = 1; i <= n1; i++) if (cells("excel", first[i])) printf "| %s | first | %d |\n", first[i], cells("excel", first[i])
  for (i = 1; i <= n2; i++) if (cells("excel", four[i])) printf "| %s | part 4 | %d |\n", four[i], cells("excel", four[i])
  print ""
  print "## Not called by any cell of an Excel-written workbook (decision 2: not yet proven against Excel)"
  print ""
  list("first set", "of 33", n1, first, "excel")
  list("part 4", "of 19", n2, four, "excel")
  print ""
  print "## Called by no formula cell of any producer"
  print ""
  out1 = ""; k1 = 0
  for (i = 1; i <= n1; i++) if (!cells("excel", first[i]) && !cells("other", first[i]) && !cells("absent", first[i])) { out1 = out1 (k1 ? ", " : "") first[i]; k1++ }
  out2 = ""; k2 = 0
  for (i = 1; i <= n2; i++) if (!cells("excel", four[i]) && !cells("other", four[i]) && !cells("absent", four[i])) { out2 = out2 (k2 ? ", " : "") four[i]; k2++ }
  printf "- first set: %d: %s\n", k1, (k1 ? out1 : "none")
  printf "- part 4: %d: %s\n", k2, (k2 ? out2 : "none")
  printf "- together: %d\n", k1 + k2
  print ""
  print "## First-set formula cells by producer and plan key"
  print ""
  print "| producer | plan key | cells |"
  print "|---|---|---|"
  nk = 0
  for (k in t) if (k ~ /^first_set[.]/) keys[++nk] = k
  for (i = 1; i <= nk; i++) for (j = i + 1; j <= nk; j++) if (keys[j] < keys[i]) { x = keys[i]; keys[i] = keys[j]; keys[j] = x }
  for (p = 1; p <= np; p++) for (i = 1; i <= nk; i++) {
    split(keys[i], a, ".")
    if (a[2] == prod[p] && a[3] != "cells") printf "| %s | %s | %d |\n", prod[p], a[3], t[keys[i]]
  }
  for (p = 1; p <= np; p++) printf "| %s | all | %d |\n", prod[p], t["first_set." prod[p] ".cells"]
}
