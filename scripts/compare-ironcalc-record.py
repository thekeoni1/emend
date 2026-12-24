#!/usr/bin/env python3
"""Write the ironcalc comparison record
(specs/0067-ironcalc-comparison.md, "The record"; planning's ruling A 4: a
renamed copy of scripts/compare-umya-record.py, its headings and package
names changed and the values tables added).

usage: python3 -I -B compare-ironcalc-record.py --facts <file> --licences <file>
           --subset <ids file> --values <calc-survey --values output>
           --whole <calc-survey --whole output>
           --emend-values <calc-survey --values output over emend-calc's values>
           --run <op>:<tool>:<label>:<run dir> ... > <record.md>

Reads, for each --run, the run directory's summary.<label>.tsv and
run.<label>.tsv, as scripts/passthrough-run.sh writes them. Prints counts,
times and bytes only: ids, never a name or a path under the corpus.

--facts holds "key<TAB>value" lines printed in the record's head, in order.
--licences holds "name<TAB>version<TAB>licence<TAB>host" lines, host "yes" for
a package in the build tree of this host and "no" for one another target
alone needs. --subset holds one 12-digit id per line: the second total of
every table is over these ids (the 27 of
records/compare-m6p6-2026-10-24-d88f735.md).

--values, --whole and --emend-values are calc-survey's standard output for
the ironcalc values, the fresh emend-calc run and the --values run over
emend-calc's own values (control 1's input, for the splits of differ made
the same way; planning's ruling B 2); only their `total` lines and the
workbook producer counts are read (ids, keys and counts alone). The values
tables give each tool's classes twice: over the workbooks Excel wrote and
over all.
"""

import statistics
import sys

SUMMARY_COLUMNS = ("id label producer tags outcome exit signal wall_s peak_rss_kb in_bytes out_bytes "
                   "diff_exit identical recompressed changed dropped added flagged order_preserved "
                   "comment_equal files_identical leftover lo lo_in").split()
OUTCOMES = ("ok", "error", "timeout", "panic", "crash")
ENTRY_COLUMNS = ("identical", "recompressed", "changed", "dropped", "added")
VERDICTS = ("ok", "fail", "error", "-")


def die(message):
    sys.stderr.write("error: %s\n" % message)
    sys.exit(2)


def is_id(value):
    return len(value) == 12 and all(c in "0123456789abcdef" for c in value)


def read_tsv(path, columns=None):
    try:
        with open(path, encoding="utf-8") as handle:
            lines = handle.read().split("\n")
    except OSError:
        die("cannot read a run file")
    if lines and lines[-1] == "":
        lines.pop()
    if not lines:
        die("an empty run file")
    head = lines[0].split("\t")
    if columns is not None and tuple(head) != tuple(columns):
        die("a summary file has another header")
    rows = []
    for line in lines[1:]:
        cells = line.split("\t")
        if len(cells) != len(head):
            die("a run file row has %d cells, not %d" % (len(cells), len(head)))
        rows.append(dict(zip(head, cells)))
    return rows


def median(values):
    return "%.2f" % statistics.median(values) if values else "-"


def largest(values, form):
    return form % max(values) if values else "-"


def totals(rows):
    out = {"files": len(rows)}
    for outcome in OUTCOMES:
        out[outcome] = sum(1 for r in rows if r["outcome"] == outcome)
    for column in ENTRY_COLUMNS:
        out[column] = sum(int(r[column]) for r in rows if r[column] != "")
    for column in ("lo", "lo_in"):
        for verdict in VERDICTS:
            out["%s %s" % (column, verdict)] = sum(1 for r in rows if r[column] == verdict)
    walls = [float(r["wall_s"]) for r in rows if r["wall_s"] != ""]
    rss = [int(r["peak_rss_kb"]) for r in rows if r["peak_rss_kb"] != ""]
    out["wall median s"] = median(walls)
    out["wall largest s"] = largest(walls, "%.2f")
    out["peak RSS median kB"] = median(rss)
    out["peak RSS largest kB"] = largest(rss, "%d")
    return out


def survey_totals(path):
    """The `total` lines of a calc-survey output, by key."""
    totals = {}
    try:
        lines = open(path, encoding="utf-8").read().split("\n")
    except OSError:
        die("cannot read a calc-survey output")
    for line in lines:
        cells = line.split("\t")
        if len(cells) == 3 and cells[0] == "total":
            if cells[1] in totals:
                die("a calc-survey output repeats a total")
            try:
                totals[cells[1]] = int(cells[2])
            except ValueError:
                die("a calc-survey total is not a count")
    if not totals:
        die("a calc-survey output holds no total")
    return totals


PRODUCERS = ("excel", "other", "absent")


def values_rows(values, whole):
    """The values tables' rows: (workbooks, tool, cells...)."""
    def v(k):
        return values.get(k, 0)

    def wh(k):
        return whole.get(k, 0)

    def sum_prefix(table, prefix):
        return sum(n for k, n in table.items() if k.startswith(prefix))

    rows = []
    for title, producers in (("written by Excel", ("excel",)), ("all", PRODUCERS)):
        ic = {"read": 0, "agree": 0, "differ": 0, "absent": 0, "unread": 0}
        ec = {"read": 0, "agree": 0, "differ": 0, "kept": 0, "refused": 0, "stale": 0}
        for p in producers:
            pre = "by.values.%s." % p
            ic["read"] += v(pre + "read")
            ic["agree"] += sum_prefix(values, pre + "agree.")
            ic["differ"] += v(pre + "differ")
            ic["absent"] += v(pre + "absent")
            ic["unread"] += sum_prefix(values, pre + "unread.")
            pre = "by.whole.%s." % p
            ec["read"] += wh(pre + "read")
            ec["agree"] += sum_prefix(whole, pre + "agree.")
            ec["differ"] += wh(pre + "differ")
            ec["kept"] += wh(pre + "kept")
            ec["refused"] += sum_prefix(whole, pre + "refused.")
            ec["stale"] += wh(pre + "stale")
        workbooks = sum(values.get("producer.%s" % p, 0) for p in producers)
        rows.append((title, workbooks, "ironcalc 0.9.1", ic["read"], ic["agree"], ic["differ"],
                     ic["absent"], ic["unread"], "-", "-", "-"))
        rows.append((title, workbooks, "emend-calc", ec["read"], ec["agree"], ec["differ"],
                     "-", "-", ec["kept"], ec["refused"], ec["stale"]))
    return rows


def split_rows(tools):
    """The splits of differ (ruling B 2): for each (title, totals) of
    `tools`, over the workbooks Excel wrote and over all, the totals of
    each split key after `differ.`."""
    rows = []
    for title, prefixes in (("written by Excel", ("by.values.excel.",)),
                            ("all", tuple("by.values.%s." % p for p in PRODUCERS))):
        for tool, table in tools:
            got = {}
            for pre in prefixes:
                for k, n in table.items():
                    if k.startswith(pre + "differ"):
                        rest = k[len(pre):]
                        got[rest] = got.get(rest, 0) + n
            rows.append((title, tool, got))
    return rows


def main(argv):
    facts = licences = subset_path = values_path = whole_path = emend_values_path = None
    runs = []
    i = 0
    while i < len(argv):
        if argv[i] in ("--facts", "--licences", "--subset", "--run", "--values", "--whole",
                       "--emend-values") and i + 1 < len(argv):
            key, value = argv[i], argv[i + 1]
            if key == "--facts":
                facts = value
            elif key == "--licences":
                licences = value
            elif key == "--subset":
                subset_path = value
            elif key == "--values":
                values_path = value
            elif key == "--whole":
                whole_path = value
            elif key == "--emend-values":
                emend_values_path = value
            else:
                parts = value.split(":", 3)
                if len(parts) != 4:
                    die("--run takes <op>:<tool>:<label>:<run dir>")
                runs.append(parts)
            i += 2
        else:
            die("unknown argument")
    if not (facts and licences and subset_path and values_path and whole_path and emend_values_path
            and runs):
        die("--facts, --licences, --subset, --values, --whole, --emend-values and at least one --run "
            "are needed")
    values = survey_totals(values_path)
    emend_values = survey_totals(emend_values_path)
    whole = survey_totals(whole_path)

    try:
        subset = [l.strip() for l in open(subset_path, encoding="utf-8") if l.strip()]
    except OSError:
        die("cannot read the subset file")
    if not all(is_id(x) for x in subset) or len(set(subset)) != len(subset):
        die("the subset file holds a line that is not a 12-digit id, or a repeated one")

    tables = []
    every = None
    for op, tool, label, directory in runs:
        rows = read_tsv("%s/summary.%s.tsv" % (directory, label), SUMMARY_COLUMNS)
        settings = read_tsv("%s/run.%s.tsv" % (directory, label))
        if len(settings) != 1:
            die("a run directory holds %d run rows, not 1" % len(settings))
        ids = [r["id"] for r in rows]
        if not all(is_id(x) for x in ids) or len(set(ids)) != len(ids):
            die("a summary holds a bad or repeated id")
        if any(r["label"] != label for r in rows):
            die("a summary row has another label")
        if every is None:
            every = sorted(ids)
        elif sorted(ids) != every:
            die("the runs do not cover the same ids")
        missing = [x for x in subset if x not in ids]
        if missing:
            die("%d subset ids are not in a run" % len(missing))
        tables.append((op, tool, label, directory, rows, settings[0]))

    out = []
    w = out.append
    w("# ironcalc comparison, specs/0067 P1")
    w("")
    w("## What the figures can and cannot say")
    w("")
    w("ironcalc is a full calculation engine with a far larger function set than `emend-calc`. "
      "`emend-calc` computes 141 functions, 52 of them the ones this test corpus uses, after an edit, "
      "and leaves the rest of the file as it was. The corpus chose those 52 and calls none of the other "
      "89, so the calculation figures below favour `emend-calc` (`specs/0067-ironcalc-comparison.md`, decision 2). "
      "`TODAY` and `NOW`: ironcalc reads the system clock on the run day named in the facts, while "
      "`calc-survey --whole` takes the day from each workbook; this difference in the day's source "
      "favours `emend-calc` too (planning's ruling A 2).")
    w("")
    w("Written by `scripts/compare-ironcalc-record.py` from the run directories' summary and run files "
      "and calc-survey's totals "
      "(`specs/0067-ironcalc-comparison.md`, \"The round trip\" and \"The values\"). Counts, times and bytes "
      "only; ids, never a name. Each tool's output is compared with its input by `xlsx-diff`; the two "
      "tools' outputs are never compared with each other. Wall time and peak RSS are the process's "
      "own, as `scripts/passthrough-run.sh` measures them. Medians are over the rows that hold a "
      "value. A refusal (error), panic or timeout is a result, counted, not fixed and not retried.")
    w("")
    w("## Facts")
    w("")
    try:
        for line in open(facts, encoding="utf-8"):
            line = line.rstrip("\n")
            if not line:
                continue
            key, _, value = line.partition("\t")
            w("- %s: %s" % (key, value))
    except OSError:
        die("cannot read the facts file")
    w("")

    head = (["op", "tool", "label", "files"] + list(OUTCOMES) + list(ENTRY_COLUMNS)
            + ["lo %s" % v for v in VERDICTS] + ["lo_in %s" % v for v in VERDICTS]
            + ["wall median s", "wall largest s", "peak RSS median kB", "peak RSS largest kB"])
    for title, keep in (("all %d workbooks of the corpus manifest" % len(every), None),
                        ("the %d workbooks of records/compare-m6p6-2026-10-24-d88f735.md" % len(subset), set(subset))):
        w("## Totals over %s" % title)
        w("")
        w("| " + " | ".join(head) + " |")
        w("| " + " | ".join("---" for _ in head) + " |")
        for op, tool, label, _, rows, _ in tables:
            picked = [r for r in rows if keep is None or r["id"] in keep]
            t = totals(picked)
            cells = [op, tool, label] + [str(t[k]) for k in head[3:]]
            w("| " + " | ".join(cells) + " |")
        w("")

    w("## The values")
    w("")
    w("Each formula cell `calc-survey --whole` reads, classed by `calc-survey --values` against the "
      "value the workbook cached, by the rule of `docs/measurements.md` (\"Calculation\"). ironcalc: "
      "agree, differ, absent (ironcalc holds no value for the cell), unread (the workbook's values "
      "were not written: ironcalc refused, panicked or timed out). emend-calc: the fresh `--whole` "
      "run's outcomes; kept, refused and stale cells have no computed value.")
    w("")
    vhead = ["workbooks", "count", "tool", "read", "agree", "differ", "absent", "unread", "kept",
             "refused", "stale"]
    w("| " + " | ".join(vhead) + " |")
    w("| " + " | ".join("---" for _ in vhead) + " |")
    for row in values_rows(values, whole):
        w("| " + " | ".join(str(c) for c in row) + " |")
    w("")
    w("ironcalc, beside the classes (all workbooks):")
    w("")
    for key in ("values.differ.error", "values.differ.error_text", "values.differ.fn.TODAY",
                "values.differ.fn.NOW", "values.extra", "values.unread.refused",
                "values.unread.panic", "values.unread.timeout", "values.unread.crash",
                "values.unread.missing",
                "values.unread.sheets_differ", "values.unread.malformed"):
        w("- `%s`: %d" % (key, values.get(key, 0)))
    w("")
    w("`values.differ.error` counts the cells where ironcalc gives an error and the cache holds "
      "none. `values.differ.fn.TODAY` and `.NOW` count the cells whose own formula calls the "
      "function; a cell that reads such a cell is not in those counts.")
    w("")
    w("The cached value is the oracle for both tools: each tool's value is compared with the value "
      "the workbook's producer saved. Of the %d workbooks, Excel wrote %d; %d were written by "
      "another producer and %d name no producer, and their cached values are what that producer "
      "saved, not Excel's." % (sum(values.get("producer.%s" % p, 0) for p in PRODUCERS),
                               values.get("producer.excel", 0), values.get("producer.other", 0),
                               values.get("producer.absent", 0)))
    w("")
    w("## The cells that differ, split (planning's ruling B 2)")
    w("")
    w("Each split is made the same way for both tools: ironcalc's values and `emend-calc`'s own, "
      "read by `calc-survey --values`. A differing cell is root when no formula cell it reads "
      "directly (by a reference, a name or a table) differs or is unread, and dependent when one "
      "does, so a dependent cell may differ only because what it reads differs. A reference made "
      "while the formula is evaluated (OFFSET, INDIRECT) is not an edge, so a cell that reads "
      "another only that way counts as root. Near means the two "
      "numbers agree to a relative 1e-9; far means they do not.")
    w("")
    tools = (("ironcalc 0.9.1", values), ("emend-calc", emend_values))
    rows = split_rows(tools)
    shead = ["workbooks", "tool", "differ", "root", "dependent", "number near", "number far"]
    w("| " + " | ".join(shead) + " |")
    w("| " + " | ".join("---" for _ in shead) + " |")
    for title, tool, got in rows:
        w("| %s | %s | %d | %d | %d | %d | %d |" % (
            title, tool, got.get("differ", 0), got.get("differ.root", 0), got.get("differ.dependent", 0),
            got.get("differ.number.near", 0), got.get("differ.number.far", 0)))
    w("")
    nb = sum(got.get("differ.graph_not_built", 0) for _, _, got in rows)
    w("Cells whose workbook's graph was not built (too many edges), neither root nor dependent: %d."
      % nb)
    w("")
    pairs = sorted({k for _, _, got in rows for k, n in got.items()
                    if k.startswith("differ.types.") and n})
    w("By the pair of types, the cache's and the tool's (a column for each pair counted):")
    w("")
    thead = ["workbooks", "tool"] + [k[len("differ.types."):].replace("_", " / ") for k in pairs]
    w("| " + " | ".join(thead) + " |")
    w("| " + " | ".join("---" for _ in thead) + " |")
    for title, tool, got in rows:
        w("| " + " | ".join([title, tool] + [str(got.get(k, 0)) for k in pairs]) + " |")
    w("")
    fns = sorted({k for _, _, got in rows for k, n in got.items()
                  if k.startswith("differ.root.fn.") and n})
    w("The root cells by each listed standard function the formula calls; `unlisted` when it calls "
      "a function outside the list, `none` when it calls none, `unparsed` when it does not parse. "
      "A cell that calls two functions counts under both, so a row's counts can add up to more "
      "than its root cells. The counts name what a formula calls, which is not proof of the cause "
      "of the difference.")
    w("")
    fhead = ["function", "Excel: ironcalc 0.9.1", "Excel: emend-calc", "all: ironcalc 0.9.1",
             "all: emend-calc"]
    w("| " + " | ".join(fhead) + " |")
    w("| " + " | ".join("---" for _ in fhead) + " |")
    for k in fns:
        w("| %s | %s |" % (k[len("differ.root.fn."):],
                           " | ".join(str(got.get(k, 0)) for _, _, got in rows)))
    w("")
    w("## The runs")
    w("")
    w("| op | tool | label | run directory | commit | timeout s | memory MiB | lo timeout s | tool sha256 | xlsx-diff sha256 | tool args | started | ended |")
    w("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for op, tool, label, directory, _, s in tables:
        name = directory.rstrip("/").rsplit("/", 1)[-1]
        w("| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (
            op, tool, label, name, s["commit"], s["timeout_s"], s["memory_mib"], s["lo_timeout_s"],
            s["passthrough_sha256"], s["xlsx_diff_sha256"], s["tool_args"] or "-", s["started"], s["ended"]))
    w("")

    w("## Every workbook, every run")
    w("")
    w("| id | in subset | op | tool | outcome | exit | wall s | peak RSS kB | identical | recompressed | changed | dropped | added | lo | lo_in |")
    w("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    keep = set(subset)
    for x in every:
        for op, tool, _, _, rows, _ in tables:
            r = next(r for r in rows if r["id"] == x)
            w("| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (
                x, "yes" if x in keep else "no", op, tool, r["outcome"], r["exit"] or "-", r["wall_s"] or "-",
                r["peak_rss_kb"] or "-", r["identical"] or "-", r["recompressed"] or "-", r["changed"] or "-",
                r["dropped"] or "-", r["added"] or "-", r["lo"], r["lo_in"]))
    w("")

    w("## The program's dependency tree and its licences")
    w("")
    w("Every package of `tools/ironcalc-compare/Cargo.lock` for every target, from `cargo metadata`; "
      "\"host\" yes for a package in this host's build tree (`cargo tree -e normal,build`).")
    w("")
    w("| package | version | licence | host |")
    w("| --- | --- | --- | --- |")
    try:
        for line in open(licences, encoding="utf-8"):
            line = line.rstrip("\n")
            if not line:
                continue
            cells = line.split("\t")
            if len(cells) != 4:
                die("a licence line has %d cells, not 4" % len(cells))
            w("| %s |" % " | ".join(cells))
    except OSError:
        die("cannot read the licence file")
    w("")
    sys.stdout.write("\n".join(out))


if __name__ == "__main__":
    main(sys.argv[1:])
