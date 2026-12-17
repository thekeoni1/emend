#!/usr/bin/env python3
"""Write the office_oxide comparison record
(specs/0067-ironcalc-comparison.md, Amendment 1 and planning's ruling D).

A renamed copy of scripts/compare-umya-record.py (ruling D 3), with the
title, the spec, the package path and two fixed sections changed: what the
library's save does, as a reading of the 0.1.17 source beside the
documentation's own words (ruling D 5), and how the edit finds its row.

usage: python3 -I -B compare-office-oxide-record.py --facts <file> --licences <file>
           --subset <ids file> --run <op>:<tool>:<label>:<run dir> ... > <record.md>

Reads, for each --run, the run directory's summary.<label>.tsv,
run.<label>.tsv and entries.<label>.tsv, as scripts/passthrough-run.sh writes
them; the entries file gives the split of each changed count by entry name
(planning's ruling E 1 and 2), printed as counts. Prints counts,
times and bytes only: ids, never a name or a path under the corpus.

--facts holds "key<TAB>value" lines printed in the record's head, in order.
--licences holds "name<TAB>version<TAB>licence<TAB>host" lines, host "yes" for
a package in the build tree of this host and "no" for one another target
alone needs. --subset holds one 12-digit id per line: the second total of
every table is over these ids (the 27 of
records/compare-m6p6-2026-10-24-d88f735.md).
"""

import statistics
import sys

SUMMARY_COLUMNS = ("id label producer tags outcome exit signal wall_s peak_rss_kb in_bytes out_bytes "
                   "diff_exit identical recompressed changed dropped added flagged order_preserved "
                   "comment_equal files_identical leftover lo lo_in").split()
OUTCOMES = ("ok", "error", "timeout", "panic", "crash")
ENTRY_COLUMNS = ("identical", "recompressed", "changed", "dropped", "added")
ENTRIES_HEAD = ("id", "label", "row", "name", "status")
SPLIT = ("content types", "relationships", "other")


def part_class(name):
    """The class of a changed entry by its name (ruling E 1)."""
    if name.lower() == "[content_types].xml":
        return "content types"
    if name.endswith(".rels"):
        return "relationships"
    return "other"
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


def main(argv):
    facts = licences = subset_path = None
    runs = []
    i = 0
    while i < len(argv):
        if argv[i] in ("--facts", "--licences", "--subset", "--run") and i + 1 < len(argv):
            key, value = argv[i], argv[i + 1]
            if key == "--facts":
                facts = value
            elif key == "--licences":
                licences = value
            elif key == "--subset":
                subset_path = value
            else:
                parts = value.split(":", 3)
                if len(parts) != 4:
                    die("--run takes <op>:<tool>:<label>:<run dir>")
                runs.append(parts)
            i += 2
        else:
            die("unknown argument")
    if not (facts and licences and subset_path and runs):
        die("--facts, --licences, --subset and at least one --run are needed")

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
        entries = read_tsv("%s/entries.%s.tsv" % (directory, label))
        if entries and tuple(list(entries[0].keys())[:5]) != ENTRIES_HEAD:
            die("an entries file has another header")
        changed = {}
        for e in entries:
            if e["status"] == "changed":
                key = (e["id"], part_class(e["name"]))
                changed[key] = changed.get(key, 0) + 1
        for r in rows:
            want = int(r["changed"]) if r["changed"] != "" else 0
            if sum(changed.get((r["id"], c), 0) for c in SPLIT) != want:
                die("an entries file does not give a summary row's changed count")
        tables.append((op, tool, label, directory, rows, settings[0], changed))

    out = []
    w = out.append
    w("# office_oxide comparison, specs/0067 P1b")
    w("")
    w("Written by `scripts/compare-office-oxide-record.py` from the run directories' summary and run files "
      "(`specs/0067-ironcalc-comparison.md`, Amendment 1 and planning's ruling D). Counts, times and bytes "
      "only; ids, never a name. Each tool's output is compared with its input by `xlsx-diff`; the two "
      "tools' outputs are never compared with each other. Wall time and peak RSS are the process's "
      "own, as `scripts/passthrough-run.sh` measures them. Medians are over the rows that hold a "
      "value. A refusal (error), panic or timeout is a result, counted, not fixed and not retried.")
    w("")
    w("## What the library says its save does, and what its source does")
    w("")
    w("The documentation says: \"EditableDocument runs read-modify-write while preserving every "
      "unmodified OPC part (images, charts, styles, relationships) verbatim.\" (office.oxide.fyi, "
      "`/docs/getting-started/rust`, its section \"Editing\"), and \"The document is loaded in its "
      "entirety (all OPC parts) so that unmodified parts are preserved verbatim on save.\" (docs.rs, "
      "`office_oxide::edit::EditableDocument`, 0.1.17).")
    w("")
    w("The rest of this section is the implementing session's reading of the 0.1.17 source "
      "(`src/core/editable.rs` and `src/core/opc.rs`), not a measurement; the tables below are the "
      "measurement. Opening reads every zip entry into memory except directories, "
      "`[Content_Types].xml` and the relationships parts, and an XML part not in UTF-8 is transcoded "
      "to UTF-8 as it is read. Saving writes a new archive: every part's bytes in name order, each "
      "compressed with Deflate; each part's relationships, `_rels/.rels` and `[Content_Types].xml` "
      "serialised again from the parsed model; a relationships part whose source part is not in the "
      "package is not written. Nothing here is a conclusion about the figures.")
    w("")
    w("The edit (planning's ruling D 1 and 2): the cells of the `edit` op of `scripts/openpyxl-ops.py`, "
      "42.5 in column A, \"emend compare\" in B and true in C of the row below M, written with "
      "`EditableDocument::set_cell` and `save`. The first worksheet and M are found by one read with "
      "the library's own reader, `office_oxide::xlsx::XlsxDocument::open`: the first sheet of kind "
      "worksheet, and M the largest row number among its rows. That read writes nothing. M can "
      "differ from openpyxl's `max_row` where a row holds no cell.")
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
        for op, tool, label, _, rows, _, _ in tables:
            picked = [r for r in rows if keep is None or r["id"] in keep]
            t = totals(picked)
            cells = [op, tool, label] + [str(t[k]) for k in head[3:]]
            w("| " + " | ".join(cells) + " |")
        w("")

    w("## The changed entries, split by part")
    w("")
    w("Each changed count of the totals above, split by the entry's name (planning's ruling E): the "
      "content types part `[Content_Types].xml`; the relationships parts, whose names end `.rels`; "
      "every other part. A changed entry's uncompressed bytes differ from the input's; a recompressed "
      "one holds the same uncompressed bytes under other compression.")
    w("")
    split_head = ["op", "tool", "label", "files", "changed"] + list(SPLIT)
    for title, keep in (("all %d workbooks" % len(every), None),
                        ("the %d workbooks of records/compare-m6p6-2026-10-24-d88f735.md" % len(subset), set(subset))):
        w("Over %s:" % title)
        w("")
        w("| " + " | ".join(split_head) + " |")
        w("| " + " | ".join("---" for _ in split_head) + " |")
        for op, tool, label, _, rows, _, changed in tables:
            ids = [r["id"] for r in rows if keep is None or r["id"] in keep]
            parts = [sum(changed.get((x, c), 0) for x in ids) for c in SPLIT]
            cells = [op, tool, label, str(len(ids)), str(sum(parts))] + [str(n) for n in parts]
            w("| " + " | ".join(cells) + " |")
        w("")

    w("## The runs")
    w("")
    w("| op | tool | label | run directory | commit | timeout s | memory MiB | lo timeout s | tool sha256 | xlsx-diff sha256 | tool args | started | ended |")
    w("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for op, tool, label, directory, _, s, _ in tables:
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
        for op, tool, _, _, rows, _, _ in tables:
            r = next(r for r in rows if r["id"] == x)
            w("| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (
                x, "yes" if x in keep else "no", op, tool, r["outcome"], r["exit"] or "-", r["wall_s"] or "-",
                r["peak_rss_kb"] or "-", r["identical"] or "-", r["recompressed"] or "-", r["changed"] or "-",
                r["dropped"] or "-", r["added"] or "-", r["lo"], r["lo_in"]))
    w("")

    w("## The program's dependency tree and its licences")
    w("")
    w("Every package of `tools/office-oxide-roundtrip/Cargo.lock` for every target, from `cargo metadata`; "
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
