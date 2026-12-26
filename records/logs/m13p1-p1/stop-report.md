# specs/0072 P1: stop report after the dry run

2026-12-26, the implementing session, HEAD
a7c1e262cdf5741aa236de8698707a2afc34041a, 3 ahead of origin's a887013,
nothing pushed, tree clean.

## Commits since a887013

- 92f0e64 the spec and the roadmap
- 65a9ecb ruling A; the spec's sha256 b870faed..., as given
- a7c1e26 `scripts/size-attribution.py` and
  `scripts/size-attribution-test.py`

## The dry run

One, 19:47:38Z to 20:00:33Z, exit 0: 83 as expected, 0 not, 0 FINDING.
No home path in the log.

- <phase>/dry1/run.log, 1127 lines, sha256
  13f4462406ce94825ecdd4c337dcd839a40ad5e9648e614717b5677c90dc4e94
- <phase>/dry1/record.md, sha256
  457b1ded9699c4010fa61e4dcd61e0f8313bf45c2ff2bf13d1a5fdee4dab6060
- <phase>/dry1/units.txt, every piece of the core probe, sha256
  00d23e88c3fc41eefbbe9112e319dd5ec5b19589c09000d27205ea04499d4f7e
- driver <phase>/scripts/m13p1-p1-run.sh, sha256
  eb3f1049c118777057667e986b9f593051381ba7911cb24609f32f619232f683

What it shows:

- Budget 456360 (989576 less 533216), unchanged.
- In both probes every section of the build with symbols equals the
  stripped build's, by size and by content, the build id's content apart.
- The owners sum to 989576 and 533216, the padding measured from the
  addresses, not taken as a remainder.
- Added over the zip-xml probe: the core 233054; the standard library
  123577 (of it "std for emend" 50876); zip 41835; the compressor 37530;
  quick-xml 14573; other crates 3242; the probe -5777; not attributed
  7813; no owner 513. Sum 456360.
- The gate's nine steps pass, both targets. The script's test: 47 ok.
- Controls: a changed byte, a removed map line, the other probe's map, a
  renamed crate, a budget and a ladder one byte off, a planted path and a
  planted address, each caught.

## To read before the word

1. Before the dry run I rehearsed the driver's record, controls and scans
   on the design note's trial builds, with no build, no gate step and no
   privacy lane, to find driver faults cheaply. It had no failure. Its
   record's tables equal the dry run's.
2. The note put `miniz_oxide` with the compressor. It is in the standard
   library's group: `cargo tree` for the probe does not list it, so it
   comes with the standard library's backtrace code. It adds 0.
3. The note's TRIAL table differs a little from the record (emend 233062
   there, 233054 here): the script also follows references through the
   offset table.
4. Ruling A 3 asks for `main` in both probes: 32850 and 1730. The zip-xml
   probe's inlined code is in its `run`, 37527, so the record also lists
   the five largest functions of each probe.
5. The script does not follow 38 relocations of type 17 (thread-local),
   both probes together. The record says so.
6. The log prints the record whole, and its headings begin "# " like the
   driver's own lines.
7. The maps' sha256 change with the build directory, so the logged run's
   will differ from the dry run's.
8. For the logged run the driver gains one commit in its list, the doc
   commit of your word. No other change is planned.

## ASK

Should units.txt (every piece with its owner and bytes, no path) go under
`records/logs/m13p1-p1` with the log? The trim candidates' note will cite
it. I would include it.
