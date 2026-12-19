emend Excel check, Milestone 12 (specs/0071). Every value in the three
workbooks is fictional.

1. Close Excel. Unzip this folder anywhere.
2. In PowerShell, from this folder, run:
   powershell -ExecutionPolicy Bypass -File .\excel-check-open.ps1 -Mode cases12
   Excel opens each workbook under files\, calculates it and closes it
   without saving. Nothing is saved.
3. If the script prints anything before Excel starts, copy it all into
   the checklist's "messages" line: the script could not be run before it
   came to you.
4. Fill checklist.txt and save it as checklist-filled.txt.
5. Send back: results-cases12.txt, machine-cases12.txt and
   checklist-filled.txt.
