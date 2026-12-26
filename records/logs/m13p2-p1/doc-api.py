"""One line per rustdoc page: path and sha256 of its text, source links and
line numbers taken out. usage: doc-api.py <doc/emend dir> [--dump page]"""
import hashlib, html, pathlib, re, sys
root = pathlib.Path(sys.argv[1])
def text(p):
    s = p.read_text(encoding="utf-8")
    s = re.sub(r'<a class="src[^>]*>.*?</a>', "", s)
    s = re.sub(r'href="[^"]*src/emend/[^"]*"', "", s)
    return html.unescape(re.sub(r"<[^>]+>", "\n", s))
for p in sorted(root.rglob("*.html")):
    print(hashlib.sha256(text(p).encode()).hexdigest(), p.relative_to(root))
