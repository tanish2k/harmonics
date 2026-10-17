"""Convert a page range of the book with Docling, for the stage-2 tool evaluation.

Modes:
  standard  layout model + the PDF's own OCR text layer + CodeFormula for equations (LaTeX)
  vlm       GraniteDocling-258M (MLX on Apple Silicon) reads each page image end to end

Usage: uv run python run.py MODE PDF FIRST LAST OUT.md
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

from docling.datamodel.base_models import InputFormat
from docling.datamodel.pipeline_options import PdfPipelineOptions, VlmPipelineOptions
from docling.document_converter import DocumentConverter, PdfFormatOption
from docling_core.types.doc import ImageRefMode


def converter(mode: str) -> DocumentConverter:
    if mode == "standard":
        opts = PdfPipelineOptions()
        opts.do_ocr = False  # the scan already has an OCR text layer
        opts.do_formula_enrichment = True
        opts.generate_picture_images = True
        opts.images_scale = 2
        return DocumentConverter(format_options={InputFormat.PDF: PdfFormatOption(pipeline_options=opts)})
    if mode == "vlm":
        from docling.datamodel import vlm_model_specs
        from docling.pipeline.vlm_pipeline import VlmPipeline

        opts = VlmPipelineOptions(vlm_options=vlm_model_specs.GRANITEDOCLING_MLX)
        opts.generate_picture_images = True
        return DocumentConverter(format_options={
            InputFormat.PDF: PdfFormatOption(pipeline_cls=VlmPipeline, pipeline_options=opts)})
    raise SystemExit(f"unknown mode {mode}")


def main() -> None:
    mode, pdf, first, last, out = sys.argv[1:6]
    out_path = Path(out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    t0 = time.time()
    result = converter(mode).convert(pdf, page_range=(int(first), int(last)))
    result.document.save_as_markdown(out_path, image_mode=ImageRefMode.REFERENCED)
    print(f"{mode}: pages {first}-{last} in {time.time() - t0:.0f} s -> {out_path}")


if __name__ == "__main__":
    main()
