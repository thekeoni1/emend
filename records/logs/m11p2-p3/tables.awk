# tables.awk: from calc-survey --compare's output, the per-workbook table
# by id and the table by producer (specs/0062 ruling N 5). Reads only lines
# whose first field is a 12-hex id; prints ids, keys and counts.
# Usage: awk -F'\t' -f tables.awk compare.txt
BEGIN {
  ncol = split("read same_double digits_15 text boolean error differ refused unparsed", col, " ")
}
$1 ~ /^[0-9a-f]{12}$/ {
  id = $1; ids[id] = 1
  if ($2 == "compare.read") v[id, "read"] = $3
  else if ($2 == "agree.same_double") v[id, "same_double"] = $3
  else if ($2 == "agree.digits_15") v[id, "digits_15"] = $3
  else if ($2 == "agree.text") v[id, "text"] = $3
  else if ($2 == "agree.boolean") v[id, "boolean"] = $3
  else if ($2 == "agree.error") v[id, "error"] = $3
  else if ($2 ~ /^differ\.(number|text|boolean|error|kind|error_value)$/) v[id, "differ"] += $3
  else if ($2 == "compare.refused") v[id, "refused"] = $3
  else if ($2 == "compare.unparsed") v[id, "unparsed"] = $3
  else if ($2 ~ /^producer\./) { p = $2; sub(/^producer\./, "", p); prod[id] = p }
}
END {
  printf "| id | producer |"; for (i = 1; i <= ncol; i++) printf " %s |", col[i]; printf "\n"
  printf "|---|---|"; for (i = 1; i <= ncol; i++) printf "---|"; printf "\n"
  n = 0; for (id in ids) list[++n] = id
  for (i = 1; i <= n; i++) for (j = i + 1; j <= n; j++) if (list[j] < list[i]) { t = list[i]; list[i] = list[j]; list[j] = t }
  for (k = 1; k <= n; k++) {
    id = list[k]; p = (id in prod) ? prod[id] : "none"
    printf "| %s | %s |", id, p
    books[p]++
    for (i = 1; i <= ncol; i++) { x = v[id, col[i]] + 0; printf " %d |", x; sum[p, col[i]] += x; all[col[i]] += x }
    printf "\n"
  }
  printf "\n| producer | workbooks |"; for (i = 1; i <= ncol; i++) printf " %s |", col[i]; printf "\n"
  printf "|---|---|"; for (i = 1; i <= ncol; i++) printf "---|"; printf "\n"
  split("excel other absent none", order, " ")
  for (o = 1; o <= 4; o++) {
    p = order[o]; if (!(p in books)) continue
    printf "| %s | %d |", p, books[p]
    for (i = 1; i <= ncol; i++) printf " %d |", sum[p, col[i]]
    printf "\n"; tb += books[p]
  }
  printf "| all | %d |", tb; for (i = 1; i <= ncol; i++) printf " %d |", all[col[i]]; printf "\n"
}
