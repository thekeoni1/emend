# tables.awk: from calc-survey --compare's output, the M11 part 3 P4
# tables (specs/0063 ruling R 2): both sets by producer, and each set's
# differences by workbook id and cause (rulings N 1 to 3 and P 3), read
# from the diag keys. Reads ids, keys and counts alone.
# Usage: awk -F'\t' -f tables.awk compare.txt
#
# A difference's cause, from its keys:
# - N 1 fewer digits written: b.equal_at_cached_digits.yes;
# - N 2 booleans written as numbers: c.boolean_number.*, and the COUNTIF
#   over them (d.COUNTIF+*);
# - P 3 the SUBTOTAL cell: d.SUBTOTAL.*;
# - N 3 last digits: the rest of b.equal_at_cached_digits.no.
# The check column is the id's differ count less the causes' sum (0
# when every difference has one cause).
BEGIN { nset = split("first part2", set, " "); np = split("excel other absent", prod, " ") }
$1 == "total" && $2 ~ /^by[.]/ { by[$2] = $3 }
$1 ~ /^[0-9a-f]{12}$/ {
  id = $1
  if ($2 ~ /^producer[.]/) { p = $2; sub(/^producer[.]/, "", p); producer[id] = p }
  if ($2 ~ /^by[.](first|part2)[.][a-z]+[.]differ$/) { s = $2; sub(/^by[.]/, "", s); sub(/[.].*/, "", s); differ[s, id] += $3; ids[s, id] = 1 }
  if ($2 ~ /^diag[.]/) {
    split($2, k, ".")
    s = k[2]
    if (k[3] == "b" && k[4] == "equal_at_cached_digits") { if (k[5] == "yes") n1[s, id] += $3; else bno[s, id] += $3 }
    if (k[3] == "c" && k[4] == "boolean_number") n2b[s, id] += $3
    if (k[3] == "d" && k[4] ~ /^COUNTIF([+]|$)/) n2c[s, id] += $3
    if (k[3] == "d" && k[4] ~ /^SUBTOTAL([+]|$)/) p3[s, id] += $3
  }
}
END {
  ncol = split("read evaluated agree.same_double agree.digits_15 agree.text agree.boolean agree.error differ refused.array", col, " ")
  print "## By producer"
  print ""
  printf "| set | producer |"; for (i = 1; i <= ncol; i++) printf " %s |", col[i]; print ""
  printf "|---|---|"; for (i = 1; i <= ncol; i++) printf "---|"; print ""
  for (a = 1; a <= nset; a++) for (b = 1; b <= np; b++) {
    printf "| %s | %s |", set[a], prod[b]
    for (i = 1; i <= ncol; i++) printf " %d |", by["by." set[a] "." prod[b] "." col[i]] + 0
    print ""
  }
  for (a = 1; a <= nset; a++) {
    s = set[a]
    print ""
    print "## Differences by cause, set " s
    print ""
    print "| id | producer | differ | N 1 fewer digits | N 2 booleans | N 2 COUNTIF | N 3 last digits | P 3 SUBTOTAL | check |"
    print "|---|---|---|---|---|---|---|---|---|"
    n = 0
    for (key in ids) { split(key, kk, SUBSEP); if (kk[1] == s && differ[s, kk[2]] > 0) list[++n] = kk[2] }
    for (i = 1; i <= n; i++) for (j = i + 1; j <= n; j++) if (list[j] < list[i]) { t = list[i]; list[i] = list[j]; list[j] = t }
    split("", tot)
    for (i = 1; i <= n; i++) {
      id = list[i]
      n3 = bno[s, id] - n2c[s, id] - p3[s, id]
      chk = differ[s, id] - n1[s, id] - n2b[s, id] - n2c[s, id] - n3 - p3[s, id]
      printf "| %s | %s | %d | %d | %d | %d | %d | %d | %d |\n", id, producer[id], differ[s, id], n1[s, id], n2b[s, id], n2c[s, id], n3, p3[s, id], chk
      tot[1] += differ[s, id]; tot[2] += n1[s, id]; tot[3] += n2b[s, id]; tot[4] += n2c[s, id]; tot[5] += n3; tot[6] += p3[s, id]; tot[7] += chk
    }
    printf "| all | | %d | %d | %d | %d | %d | %d | %d |\n", tot[1], tot[2], tot[3], tot[4], tot[5], tot[6], tot[7]
    delete list
  }
}
