"""Score a PDF-to-Markdown tool on the numbered equations of chapter 1.

Reference: hand-checked page files for PDF pages 18-40 (book/.cache/reference/ch01-claude-pilot-pages).
Candidate: any Markdown file with $$...$$ (or \\[...\\]) display math.

For each reference equation we take the candidate equation with the same tag
(or, when the tool lost the tag, the most similar one) and compare normalised
LaTeX. Normalisation removes spacing and notation variants that render the same.

Usage: python tools/eval/ocr_equations.py REF_DIR CANDIDATE.md [--show N]
"""

from __future__ import annotations

import argparse
import difflib
import re
from pathlib import Path

DISPLAY_RE = re.compile(r"\$\$(.+?)\$\$|\\\[(.+?)\\\]", re.S)
TAG_RE = re.compile(r"\\tag\*?\s*\{\s*([A-Z]?\d+\s*\.\s*\d+[a-z]?)\s*\}")
TEXT_TAG_RE = re.compile(r"\(\s*([A-Z]?\d+\s*\.\s*\d+[a-z]?)\s*\)\s*[.,]?\s*$")


def split_tag(latex: str) -> tuple[str | None, str]:
    m = TAG_RE.search(latex)
    if m:
        return re.sub(r"\s", "", m.group(1)), TAG_RE.sub("", latex)
    # Some tools keep the printed number as text at the end: "... \quad (1.28)".
    flat = latex.strip()
    m = TEXT_TAG_RE.search(flat)
    if m:
        return re.sub(r"\s", "", m.group(1)), flat[: m.start()]
    return None, latex


def normalise(latex: str) -> str:
    s = latex
    s = re.sub(r"\\begin\{(aligned|align\*?|array|split|gathered)\}(\{[^}]*\})?|\\end\{(aligned|align\*?|array|split|gathered)\}", "", s)
    s = re.sub(r"\\(mathrm|text|textrm|operatorname|mathit|boldsymbol|mathbf|mbox)\s*\{([^{}]*)\}", r"\2", s)
    s = re.sub(r"\\(left|right|big|Big|bigg|Bigg)(?![a-zA-Z])", "", s)
    s = re.sub(r"\\(quad|qquad|,|;|:|!| )", "", s)
    s = s.replace("\\tfrac", "\\frac").replace("\\dfrac", "\\frac")
    s = s.replace("\\varphi", "\\phi").replace("\\varepsilon", "\\epsilon")
    s = s.replace("\\widetilde", "\\tilde").replace("\\widehat", "\\hat").replace("\\boxed", "")
    s = re.sub(r"\\begin\{[vV]?matrix\}|\\end\{[vV]?matrix\}", "|", s)
    s = re.sub(r"\b(and|or)\b", "", s)  # connecting words between grouped lines
    s = s.replace("\\cdot", "").replace("\\times", "x").replace("&", "").replace("\\\\", "")
    s = re.sub(r"\\(rm|it|displaystyle)(?![a-zA-Z])", "", s)
    s = re.sub(r"\s+", "", s)
    s = s.replace("{", "").replace("}", "")
    return s.rstrip(".,;")


def equations(md: str) -> list[tuple[str | None, str]]:
    out = []
    for a, b in DISPLAY_RE.findall(md):
        tag, body = split_tag(a or b)
        out.append((tag, body.strip()))
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("ref_dir")
    ap.add_argument("candidate")
    ap.add_argument("--show", type=int, default=8, help="print the N worst matches")
    args = ap.parse_args()

    ref_md = "\n".join(p.read_text() for p in sorted(Path(args.ref_dir).glob("pdf-*.md")))
    ref = [(t, b) for t, b in equations(ref_md) if t]
    cand = equations(Path(args.candidate).read_text())
    # The book often prints two lines under one number ("m = ..., and K = ... (1.44)").
    # Tools may split these into an untagged block plus a tagged block, so a tag's
    # candidate text may include up to two untagged blocks just before it.
    by_tag: dict[str, list[str]] = {}
    for i, (t, b) in enumerate(cand):
        if t and t not in by_tag:
            options = [b]
            j = i - 1
            while j >= 0 and i - j <= 2 and cand[j][0] is None:
                options.append(cand[j][1] + " " + options[-1])
                j -= 1
            by_tag[t] = options

    rows = []
    for tag, body in ref:
        n_ref = normalise(body)
        if tag in by_tag:
            options = by_tag[tag]
            got = max(options, key=lambda o: difflib.SequenceMatcher(None, n_ref, normalise(o)).ratio())
            how = "tag"
        else:
            scored = [(difflib.SequenceMatcher(None, n_ref, normalise(b)).ratio(), b) for _, b in cand]
            got, how = (max(scored)[1], "nearest") if scored else ("", "none")
        sim = difflib.SequenceMatcher(None, n_ref, normalise(got)).ratio()
        rows.append((tag, how, n_ref == normalise(got), sim, body, got))

    n = len(rows)
    exact = sum(r[2] for r in rows)
    tagged = sum(r[1] == "tag" for r in rows)
    mean = sum(r[3] for r in rows) / n
    good = sum(r[3] >= 0.95 for r in rows)
    print(f"candidate: {args.candidate}")
    print(f"reference numbered equations: {n}; candidate display equations: {len(cand)}")
    print(f"tag found: {tagged}/{n}   exact (normalised): {exact}/{n}   similarity>=0.95: {good}/{n}   mean similarity: {mean:.3f}")
    for tag, how, ok, sim, body, got in sorted(rows, key=lambda r: r[3])[: args.show]:
        print(f"\n--- ({tag}) via {how}, similarity {sim:.2f}")
        print(f"  ref: {' '.join(body.split())[:160]}")
        print(f"  got: {' '.join(got.split())[:160]}")


if __name__ == "__main__":
    main()
