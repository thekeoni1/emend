"""Writes <out>, a workbook with one sheet, Data: A1 is 0, D1 is 7, and B2 and on hold IF(A1>0,<call>,0) for each line of calls.txt, each caching 999."""
import sys, zipfile
from xml.sax.saxutils import escape
F=open(sys.argv[1]).read().split('\n'); F=[f for f in F if f]
h='<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'; m='http://schemas.openxmlformats.org/spreadsheetml/2006/main'; r='http://schemas.openxmlformats.org/officeDocument/2006/relationships'; p='http://schemas.openxmlformats.org/package/2006/relationships'; o='application/vnd.openxmlformats-officedocument.spreadsheetml.'
with zipfile.ZipFile(sys.argv[2],'w') as z:
    z.writestr('[Content_Types].xml',h+f'<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="{o}sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="{o}worksheet+xml"/></Types>')
    z.writestr('_rels/.rels',h+f'<Relationships xmlns="{p}"><Relationship Id="rId1" Type="{r}/officeDocument" Target="xl/workbook.xml"/></Relationships>')
    z.writestr('xl/workbook.xml',h+f'<workbook xmlns="{m}" xmlns:r="{r}"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>')
    z.writestr('xl/_rels/workbook.xml.rels',h+f'<Relationships xmlns="{p}"><Relationship Id="rId1" Type="{r}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>')
    rows='<row r="1"><c r="A1"><v>0</v></c><c r="D1"><v>7</v></c></row>'+''.join(f'<row r="{i}"><c r="B{i}"><f>{escape("IF(A1>0,"+f+",0)")}</f><v>999</v></c></row>' for i,f in enumerate(F,2))
    z.writestr('xl/worksheets/sheet1.xml',h+f'<worksheet xmlns="{m}"><sheetData>{rows}</sheetData></worksheet>')
