"""Writes the direct download links into the web pages and the front pages.
Run it after a new version is released:  python3 .github/links.py 2.1.0   (it asks GitHub for the file sizes)"""
import re, subprocess, sys
v = sys.argv[1]; base = f"https://github.com/PureEye108/memory-film-studio/releases/download/v{v}/MemoryFilmStudio-{v}-"
def size(f):
    h = subprocess.run(["curl", "-sSLI", base + f], capture_output=True, text=True).stdout
    assert re.findall(r"^HTTP/\S+ (\d+)", h, re.M)[-1] == "200", f"not there: {base + f}"
    return round(int(re.findall(r"(?im)^content-length: *(\d+)", h)[-1]) / 1e6)
ROWS = [("windows-x64.zip", "Windows 10 or 11", "Windows 10 hoặc 11"), ("windows-arm64.zip", "Windows on ARM (Snapdragon)", "Windows chip ARM (Snapdragon)"), ("macos-apple.dmg", "Mac with Apple chip (M1 or newer)", "Mac chip Apple (M1 trở lên)"), ("macos-intel.dmg", "Mac with Intel chip", "Mac chip Intel"), ("linux-x64.AppImage", "Linux, most PCs", "Linux, đa số máy"), ("linux-arm64.AppImage", "Linux on ARM", "Linux chip ARM")]
sizes = {f: size(f) for f, *_ in ROWS}
for page, k, word in (("docs/index.html", 1, "Download"), ("docs/vi.html", 2, "Tải về")):
    s = open(page, encoding="utf-8").read()
    t = "".join(f'<tr><td>{r[k]}</td><td><a class="get" href="{base}{r[0]}" aria-label="{word}: {r[k]}">{word}</a> <span class="soft">.{r[0].rsplit(".", 1)[1]}, {sizes[r[0]]} MB</span></td></tr>' for r in ROWS)
    s, n = re.subn(r'(<section id="download"><h2>[^<]*</h2>.*?<table>).*?(</table>)', lambda m: m[1] + t + m[2], s, count=1, flags=re.S); assert n == 1
    open(page, "w", encoding="utf-8").write(s)
for page in ("README.md", "README.vi.md"):
    s = open(page, encoding="utf-8").read()
    for f in list(sizes) + ["linux-x64.tar.gz", "linux-arm64.tar.gz"]:
        s, n = re.subn(r"\[`[^`]*" + re.escape(f) + r"`\]\([^)]*\)", f"[`{f}`]({base}{f})", s); assert n == 1, (page, f)
    open(page, "w", encoding="utf-8").write(s)
print("links for", v, sizes)
