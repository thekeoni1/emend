emend Excel check, Milestone 12, round 3 (specs/0071). Every value in the
three workbooks is fictional. This folder is apart from those of rounds
1 and 2: unzip it to a new place and leave them as they are.

1. Close Excel. Unzip this folder.
2. In PowerShell, from this folder, run:
   powershell -ExecutionPolicy Bypass -File .\excel-check-open.ps1 -Mode cases12
   Excel opens each workbook under files\, calculates it and closes it
   without saving. Nothing is saved. The script is the one that ran in
   rounds 1 and 2.
3. If the script prints anything before Excel starts, copy it all into
   the checklist's "messages" line.
4. If a line the script prints or the results file says open-error, open
   that workbook by hand, let Excel repair it, and copy what it says it
   removed into the checklist's "every file" line.
5. Fill checklist.txt and save it as checklist-filled.txt.
6. Send back: results-cases12.txt, machine-cases12.txt and
   checklist-filled.txt.
