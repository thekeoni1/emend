"""Makes the crate's example `recalculate` print each formula it keeps, with its class. Usage: python3 keep.py <recalculate.rs>"""
import sys
s = open(sys.argv[1]).read(); a = '    book.write_to(output)?;\n'
assert s.count(a) == 1
open(sys.argv[1], 'w').write(s.replace(a, '    for kept in &report.kept {\n        println!("kept {kept:?}");\n    }\n' + a))
