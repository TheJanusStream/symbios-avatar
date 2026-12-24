"""stack.py OUT ACROSS ROW...: strips one under another, ACROSS of them side by side,
at most 2100 pixels wide."""
import sys
from PIL import Image

across = int(sys.argv[2])
rows = [Image.open(one).convert("RGB") for one in sys.argv[3:]]
wide, high = max(r.width for r in rows), max(r.height for r in rows)
sheet = Image.new("RGB", (across * (wide + 6) - 6, -(-len(rows) // across) * high))
for at, row in enumerate(rows):
    sheet.paste(row, (at % across * (wide + 6), at // across * high))
if sheet.width > 2100:
    sheet = sheet.resize((2100, sheet.height * 2100 // sheet.width), Image.LANCZOS)
sheet.save(sys.argv[1])
