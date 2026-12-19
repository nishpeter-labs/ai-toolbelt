"""Cuts the site's two fonts down to what it draws, and writes styles/fonts.css to match.

The fonts from npm hold every weight from thin to black and hundreds of letters and marks. The site uses a few weights
and little beyond plain English, so these small copies replace most of the download. The full files stay behind them:
a browser fetches one only when a page needs a letter the small copy leaves out, such as an é.

Run it after updating @fontsource-variable, or to add a weight or a mark:
    pip install fonttools brotli && python3 scripts/fonts.py
"""
import io
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

ROOT = Path(__file__).resolve().parent.parent
EXTENDED = "U+0100-02BA,U+02BD-02C5,U+02C7-02CC,U+02CE-02D7,U+02DD-02FF,U+0304,U+0308,U+0329,U+1D00-1DBF,U+1E00-1E9F,U+1EF2-1EFF,U+2020,U+20A0-20AB,U+20AD-20C0,U+2113,U+2C60-2C7F,U+A720-A7FF"
ENGLISH = "".join(map(chr, range(0x20, 0x7F))) + "\u00a0·–—‘’“”…×›"
MARKS = "↑↓±°§¹²³½÷¢£€™"
# Kerning and letter pairs, accents in place, and digits of one width for columns of figures.
FEATURES = ["kern", "liga", "calt", "ccmp", "locl", "mark", "mkmk", "tnum", "pnum"]

FAMILIES = [
    # family, folder, the weights the site draws it in
    ("Inter Variable", "inter", (400, 700)),
    ("Bricolage Grotesque Variable", "bricolage-grotesque", (600, 700)),
]
# The dagger benchmark tables use lives in the extended file, so it gets a tiny one of its own.
DAGGER = "†"


def cut(source: Path, letters: str, weights: tuple[int, int]) -> tuple[bytes, list[int]]:
    font = TTFont(source)
    keep = sorted({ord(c) for c in letters} & set(font.getBestCmap()))
    options = subset.Options(layout_features=FEATURES, notdef_outline=True)
    tool = subset.Subsetter(options)
    tool.populate(unicodes=keep)
    tool.subset(font)
    whole = io.BytesIO()
    font.flavor = None
    font.save(whole)
    whole.seek(0)
    font = instancer.instantiateVariableFont(TTFont(whole), {"wght": weights})
    font.flavor = "woff2"
    small = io.BytesIO()
    font.save(small)
    return small.getvalue(), keep


def ranges(codes: list[int]) -> str:
    """The letters a file really holds. One it only claims would fetch the file and find nothing there."""
    runs: list[list[int]] = []
    for c in codes:
        if runs and runs[-1][1] == c - 1:
            runs[-1][1] = c
        else:
            runs.append([c, c])
    return ",".join(f"U+{a:04X}" if a == b else f"U+{a:04X}-{b:04X}" for a, b in runs)


def face(family: str, weights: tuple[int, int], url: str, letters: str) -> str:
    return f"""@font-face {{
  font-family: '{family}';
  font-style: normal;
  font-display: swap;
  font-weight: {weights[0]} {weights[1]};
  src: url({url}) format('woff2-variations');
  unicode-range: {letters};
}}
"""


def main() -> None:
    css = """/* Written by scripts/fonts.py. The site's two fonts: a small copy of each with the letters and weights it uses, and the
   full Latin files behind them, which a browser fetches only when a page needs a letter the small copy leaves out.
   When two faces hold the same letter the later one wins, so the small copies come last. */
"""
    small = ""
    for family, folder, weights in FAMILIES:
        files = f"@fontsource-variable/{folder}/files/{folder}"
        source = ROOT / "node_modules" / f"{files}-latin-wght-normal.woff2"
        # Every face of a family names the same weights: browsers only join faces into one font when they do.
        css += face(family, weights, f"{files}-latin-ext-wght-normal.woff2", EXTENDED)
        css += face(family, weights, f"{files}-latin-wght-normal.woff2", ranges(sorted(TTFont(source).getBestCmap())))
        body, codes = cut(source, ENGLISH + MARKS, weights)
        (ROOT / f"styles/fonts/{folder}.woff2").write_bytes(body)
        small += face(family, weights, f"./fonts/{folder}.woff2", ranges(codes))
        print(f"{family}: {source.stat().st_size / 1024:.1f} KB to {len(body) / 1024:.1f} KB, {len(codes)} letters")
        if folder == "inter":
            body, codes = cut(ROOT / "node_modules" / f"{files}-latin-ext-wght-normal.woff2", DAGGER, weights)
            (ROOT / "styles/fonts/inter-dagger.woff2").write_bytes(body)
            small += face(family, weights, "./fonts/inter-dagger.woff2", ranges(codes))
            print(f"  its dagger: {len(body) / 1024:.1f} KB")
    (ROOT / "styles/fonts.css").write_text(css + small)


if __name__ == "__main__":
    main()
