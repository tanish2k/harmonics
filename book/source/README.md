# Source PDF

The ingestion tools expect this file:

| Item | Value |
|---|---|
| Path | `book/source/fletcher-rossing-physics-of-musical-instruments.pdf` |
| Book | N. H. Fletcher and T. D. Rossing, *The Physics of Musical Instruments*, Springer-Verlag |
| Edition | Corrected printing of the 1991 first edition, 21 chapters (ISBN 978-0-387-94151-6) |
| DOI | 10.1007/978-1-4612-2980-3 |
| Pages | 628 PDF pages (scanned, 600 dpi bilevel, with an OCR text layer) |
| SHA-256 | `b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675` |

The file is not in git because the book is copyrighted. Copy your own PDF to the path above.
`uv run harmonics-ingest` stops when the checksum does not match. A different scan has a
different page map, so the manifest and the figure crops would not be correct.
