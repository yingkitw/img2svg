# TODO

## Done ✅

### Core Functionality
- [x] Fix index out of bounds crash in vectorizer.rs
- [x] Fix convert_all.sh (named CLI args, set -e arithmetic, macOS date)
- [x] Rewrite vectorizer: marching-squares contour tracing (replaces edge-tracing + Moore walk)
- [x] Median-cut color quantization (replaces naive frequency-based top-N)
- [x] Merge all contours per color into single `<path>` with subpaths
- [x] Background color auto-detection → SVG `<rect>` (skip tracing largest region)
- [x] Compact SVG output: integer coords, line segments, minimal formatting
- [x] Gaussian smoothing (point-count preserving, replaces Chaikin which doubled points)
- [x] RDP path simplification with epsilon=2.0
- [x] Fix edge gaps: expanded grid (width+2)x(height+2) + edge snap after smoothing/RDP
- [x] Filter degenerate subpaths (near-zero area after snapping)
- [x] All 5 test images converting successfully with good quality

### Testing
- [x] Unit tests for image_processor (~25 tests)
- [x] Unit tests for vectorizer (~44 tests)
- [x] Unit tests for svg_generator (~11 tests)
- [x] Integration tests (38 tests): legacy pipeline, **enhanced pipeline**, **`convert` / `convert_to_svg_string`**, **`convert_enhanced` / `convert_enhanced_to_svg_string`**, **`batch_convert_enhanced`**, auto `num_colors`, **original vs enhanced parity**, **use-case examples** (logo, transparency), **superpixel/centerline/logo/EPS/autotrace/DXF/GeoJSON/Gimppath**, **coordinate precision**, **animated GIF / CMYK / WebP / BMP / JPEG**
- [x] CLI unit tests: `is_supported_image`, **`--preset`** parsing and overrides, **`--progress`** / **`--autotrace`** flags, **`--format`** inference (~21 tests, `src/cli.rs`)
- [x] MCP server unit tests: initialize, tools/list schema, tools/call validation and happy path (18 tests, `src/mcp.rs`)
- [x] MCP enhanced pipeline as default; `legacy`, `preset`, mode flags, and `output_format` parameters
- [x] MCP batch tool `convert_image_directory` + library `batch_convert_enhanced()`
- [x] Library API tests (3 doctests + 3 unit tests)
- [x] Run `cargo test` for full counts (221 lib + 239 bin + 18 `img2svg-mcp` + 38 integration + 3 doctests = 519 test executions; `cargo test --features mcp` for the MCP binary)
- [x] Criterion benchmark `benches/pipeline_comparison.rs` (original vs enhanced at 128/256/512 px)

### Project Structure
- [x] Library API (lib.rs)
- [x] CLI tool (main.rs)
- [x] MCP server (mcp.rs)
- [x] Three-in-one codebase (single Cargo.toml)
- [x] Comprehensive README documentation

### Photograph Support
- [x] Photo detection hint (>10,000 unique colors)
- [x] Image preprocessing module (preprocessor.rs)
- [x] Bilateral filter for edge-preserving smoothing
- [x] Color reduction (posterization) for cleaner regions
- [x] --preprocess CLI flag

### Enhanced Pipeline (merged from vec project)
- [x] K-means++ initialization + k-means refinement (12 iterations, early convergence, empty-cluster reseeding) for better palette
- [x] Perceptual color distance weighting (R=2, G=4, B=3)
- [x] Sobel edge detection for edge-aware quantization
- [x] Edge-aware quantization with majority-vote smoothing (multi-pass, 3×3 window)
- [x] Marching-squares contour extraction (shared with original pipeline, proven robust)
- [x] Corner-aware Bézier fitting (30° threshold detects sharp turns from marching squares)
- [x] Visvalingam-Whyatt simplification with corner preservation (replaces RDP-only)
- [x] Cubic Bézier fitting with Newton-Raphson reparameterization (replaces line segments)
- [x] G1 continuity enforcement between adjacent curves
- [x] Control point clamping to prevent overshoot
- [x] Gap-filling strokes + consecutive same-color path grouping in SVG output
- [x] Border-pixel frequency background detection (replaces largest-area)
- [x] Recoloring from original image for true color accuracy
- [x] Adaptive color count based on image size (256/128/64)
- [x] Rayon parallel path processing (smooth → simplify → Bézier fit)
- [x] Bézier pipeline promoted to default; --original flag for legacy pipeline
- [x] 15+ unit tests for enhanced pipeline modules
- [x] SVG size optimization: L for linear curves, C for true Bézier, collinear L merge
- [x] Distance-based collinear merge catches diagonal staircases from marching squares
- [x] Adaptive simplification tolerance (2x for photos, 1.5 for graphics)
- [x] Visual comparison page with lenna.png, 6 test images total
- [x] Use-case example images: logo, line_art, transparency, icon (10 images in `examples/input/`)
- [x] CLI `--preset logo|photo|icon` with tuned defaults and override semantics
- [x] Control point clamping to image bounds (fixes corner bulging in medium.png)
- [x] Auto-preprocessing for photos in enhanced pipeline (bilateral filter + color reduction)
- [x] Image corner injection: detect edge transitions after snapping, insert 90° corner points
- [x] Consecutive point dedup after snapping (fixes fitter angle detection at image corners)
- [x] Thin stripe fast path: contours < 2px height/width → direct SVG rect via svg_override
- [x] Adaptive majority-vote smoothing (4 passes for complex graphics, 2 for photos)
- [x] Batch directory processing (`-i <dir> -o <dir>`)
- [x] Large image auto-resize (`--max-size`, default 4096, Lanczos3)
- [x] Recoloring from original image (average original pixels per quantized region)
- [x] Fast LUT-based bilateral filter (precomputed range-weight LUT, fixed-point arithmetic)
- [x] Handle transparency/alpha channel in SVG output (preserve as opacity)
- [x] Add hierarchical decomposition mode (hole detection + evenodd fill-rule)
- [x] Progress logging for large image conversions
- [x] Weighted median filter
- [x] High-boost filtering
- [x] Adaptive tone mapping
- [x] Rand 0.10 API compatibility fix (`rng()` / `random_range` / `random`)
- [x] Incremental SVG generation for enhanced pipeline (writer-based `generate_enhanced_svg_to`)
- [x] SVG path string optimization (zero-length segment removal in `create_subpath_string`)
- [x] Integration tests for JPEG and BMP input formats
- [x] SmartThreshold: auto-selects Otsu vs adaptive based on histogram separability
- [x] WebP input format integration test
- [x] MCP `preprocess` parameter (uses enhanced Bézier pipeline when enabled)
- [x] MCP detailed result info (pipeline, output_size_bytes, width, height, colors_used)
- [x] Streaming SVG generation for original pipeline (`generate_svg_to`, `write_subpath_to`, `write_multi_path_to`)
- [x] Refactor `convert_to_svg_string` to use streaming `generate_svg_to`
- [x] SVG gradient detection module (`detect_gradient`, `detect_linear_gradient`, `detect_radial_gradient`)
- [x] Support for animated GIF input (frame-by-frame conversion to numbered SVGs)
- [x] Support for CMYK color space input (`cmyk_to_rgb`, `detect_color_space`, `ColorSpace`)
- [x] Library `convert_enhanced()` / `convert_enhanced_to_svg_string()` / `convert_enhanced_data()` matching CLI default pipeline
- [x] Superpixel segmentation as alternative to color quantization (`--superpixel`, SLIC + `quantize_superpixel`)
- [x] Interactive parameter tuning with HTML preview grid (`--tune`, `tune::generate_tune_html`)
- [x] Export to other vector formats (`--format eps|pdf|ai`, `eps_generator` module)
- [x] Non-local means (NLM) denoising (`NonLocalMeans` in `image_filters/denoising.rs`)
- [x] Anisotropic diffusion (Perona-Malik) (`PeronaMalik` in `image_filters/denoising.rs`)
- [x] Watershed segmentation (`watershed_segment` in `image_filters/segmentation.rs`)
- [x] Mean shift segmentation (`mean_shift_filter`, SLIC superpixels in `image_filters/segmentation.rs`)
- [x] Corner optimization / curve optimization pass (`--optimize-corners`, `optimize_bezier_corners`)
- [x] Centerline tracing mode for line art (`--centerline`, `centerline_tracer`)
- [x] Batch MCP tool for directory conversion (`convert_image_directory`, `batch_convert_enhanced`)
- [x] Despeckle / speckle suppression (`despeckle.rs`, `--min-region-area`, `--no-despeckle`)
- [x] Spline optimization / curve merging pass (`optimize_bezier_curves`, `--optimize-curves`)
- [x] CLI progress bar (`--progress`) with stage-based progress reporting for enhanced pipeline
- [x] `--autotrace` mode that auto-selects tuning parameters based on image characteristics (logo / icon / photo heuristics)
- [x] Additional vector export backends: DXF, GeoJSON, Gimppath (`--format dxf|geo-json|gimppath`)
- [x] Multi-page PDF output for batch conversions (`img2svg -i dir/ -o combined.pdf` / `batch_convert_to_pdf` / MCP `convert_image_directory_to_pdf`)
- [x] Unit tests for multi-page PDF (structure, MediaBoxes, xref offsets, y-flip; 5 tests in `src/eps_generator.rs`)
- [x] Integration tests for single-page PDF export, multi-page PDF from pages, and batch directory → PDF (3 tests)
- [x] MCP `convert_image_directory_to_pdf` tool (schema + 2 tests; success path + missing-params error)
- [x] User-controlled SVG coordinate precision: `--precision` / `EnhancedOptions.coordinate_precision` / MCP `coordinate_precision` (vtracer `path_precision` parity; library API `*_prec` writers; 13 new tests)
- [x] `--stats` flag: per-file conversion summary (dimensions, paths, colors, output size, elapsed ms)
- [x] `--optimize-tolerance` / `EnhancedOptions.optimize_tolerance` / MCP `optimize_tolerance`: parameterized curve-merge tolerance (Potrace `--opttolerance` parity)
- [x] Native SVG gradient output: `--gradients` / `EnhancedOptions.detect_gradients` / MCP `gradients` wires `gradient_detector` into the enhanced pipeline — detected regions render as `<defs>` `<linearGradient>`/`<radialGradient>` fills (opt-in; detection runs against the original image; 8 new tests)
- [x] Documentation audit: fixed version drift, MCP install instructions (`--features mcp`), MCP schema enums, test counts, TOC anchors across README/SPEC/ARCHITECTURE
- [x] MEMORY.md created (pipeline, writer, CLI/MCP, and testing patterns harvested)
- [x] `--quality-preset low|medium|high` (CLI) — human-readable precision preset for SVG path coordinate decimals; overrides `--precision` when set
- [x] `--curve-tolerance` (CLI) — Bézier fitting strictness knob (default 2.0); wired through `main.rs::enhanced_options()` → `EnhancedOptions.curve_tolerance`
- [x] Whole-region gradient merging — `collect_gradient_defs` two-tier match: exact `DetectedGradient` equality first, then `gradient_is_similar` (same variant only). Merges adjacent regions with related gradients into a single `<defs>` entry
- [x] `--group-by-color` (CLI) — wrap each fill-color group in `<g data-img2svg-color="#hex">` for Inkscape-style hierarchical layers (default off; streaming-preserving)
- [x] **Generation quality pass (2026-09-09)** — four targeted improvements:
  - K-means empty-cluster reseeding (split largest cluster on empty slots), alpha-aware perceptual distance, 12-iteration refinement in `enhanced_quantizer.rs` (better palette coverage + transparency handling)
  - Interpolated (sub-pixel) marching squares: `marching_squares_contours_interp` + `build_smoothed_field` (Gaussian-blurred, bilinear-sampled) in `vectorizer.rs`; binary-mask topology preserved, edge crossings placed off the 0.5-grid for smoother contours. Wired as `--no-subpixel-contours` (default on) / `EnhancedOptions.subpixel_contours` / MCP `subpixel_contours`
  - Bézier fitter: centripetal parameterization (reduces overshoot at sharp turns) + G1 continuity that respects real sharp corners (smoothes error-split junctions without rounding off corners) in `bezier_fitter.rs`
  - Recolor methods: `RecolorMethod` enum (Mean/Median/Mode) in `enhanced_vectorizer.rs`; `--recolor-mode` CLI / `EnhancedOptions.recolor_method` / MCP `recolor_method` — median/mode avoid muddy averaged colors in flat-color graphics

- [x] Documentation audit 2026-09-26: fixed stale test counts (cli 13→21, mcp 14→17, vectorizer 41→44, svg_generator 26→11, enhanced_vectorizer 18→25), k-means "8 iterations" → 12, ARCHITECTURE PCA → multi-candidate gradient fit, README `--curve-tolerance` "with --optimize-curves" → always-effective fitting strictness, added missing `--optimize-tolerance` to SPEC, removed duplicate ToC entry, removed unused `svg` crate dependency, removed WASM out-of-scope mention; AGENTS.md adopted scorecard step, web2md research conventions, and memory-quality additions from sibling project

- [x] MCP wiring for `curve_tolerance` / `group_by_color` (2026-09-26): new `DEFAULT_CURVE_TOLERANCE` constant in `enhanced_vectorizer`, re-exported at crate root; both params added to MCP `ConvertToolArgs`, `shared_convert_properties()`, and tool schemas (PDF tool omits `group_by_color` — SVG-only concern); schema + wiring tests (18 MCP tests total)

- [x] Documentation audit 2026-12-12: verified fresh `cargo test --features mcp` = 519 executions (221 lib + 239 bin + 18 MCP + 38 integration + 3 doctests, all passing); fixed AGENTS.md "502" → 501 non-MCP executions; corrected `region_extractor.rs` descriptions in AGENTS/ARCHITECTURE (border-pixel background detection only — no flood-fill/Moore tracing); added missing `extra_backends.rs` to ARCHITECTURE module tree; synced ARCHITECTURE/AGENTS examples trees (compare.html, convert_all.sh, output/enhanced+original dirs, quality_gallery.png, stray input/simple.svg); SPEC.md clarified that `--colors`/`--threshold`/`--smooth` numeric ranges are MCP-schema limits and marked threshold/smooth as `--original`-only; fixed `--format` bullet indentation; removed stray `examples/input/simple.svg` and unreferenced `examples/compare.html`

## Pending 🚧

*(none — all planned items implemented)*

## Maybe / Future Considerations 💭

Seeded by competitive intelligence (Potrace / vtracer / Inkscape, 2026-09-08):

- [x] Whole-region gradient merging: detect one gradient spanning multiple adjacent quantized bands (current detection is per-band; see MEMORY.md gradient notes) — **done 2026-09-15**: two-tier match (exact equality + same-variant similarity) in `collect_gradient_defs`
- [x] Multi-color hierarchical SVG layers (Inkscape-style grouped paths per color) — **done 2026-09-15**: `--group-by-color` flag wraps each fill-color group in `<g data-img2svg-color="#hex">`; streaming-preserving; default off
- [ ] vtracer-style stacked vs cutout layer hierarchy modes
- [ ] Plugin system for custom color quantization algorithms
- [ ] Machine learning-based color palette generation
- [ ] Support for spot color (Pantone) matching
- [ ] Layer-aware vectorization for Photoshop files
- [ ] Vector-to-raster comparison tools

### Competitive gaps (from Potrace, vtracer, Inkscape trace)
- [x] Corner optimization / curve optimization pass (Potrace-style)
- [x] Centerline tracing mode for line art (vtracer)
- [x] Multi-pass outline + fill separation for logos
- [x] CLI `--preset logo|photo|icon` with tuned defaults
- [x] CLI progress bar (Potrace `--progress`)
- [x] DXF / GeoJSON / Gimppath export backends (Potrace)
- [x] Auto-algorithm selection / `--autotrace` mode (Inkscape Autotrace)
- [x] Multi-page PDF output for batch conversions (Potrace / Inkscape)

### Out of scope (will not implement)
- GUI application / live interactive preview server (CLI and library only)
- Optical character recognition (OCR) text preservation (no OCR dependency)

### Learned from ../svgar (2026-12-12)

svgar is the TypeScript port of this crate's enhanced pipeline plus a web app. Capabilities it has that img2svg lacks, roughly in priority order:

- [x] **Seeded/deterministic k-means (`--seed`)** — **done 2026-12-12**: `EnhancedOptions.seed: Option<u64>` → `quantize_edge_aware_seeded` (`StdRng::seed_from_u64`); CLI `--seed`, MCP `seed` on all 3 tools; byte-identical SVG verified on icon.png + lenna.png. Also fixed latent nondeterminism: HashMap-iteration tie-breaks in `despeckle.rs`, `enhanced_vectorizer.rs`, `vectorizer.rs`, `region_extractor.rs` (the seed alone wasn't enough — despeckle neighbor-merge ties and color-list ordering leaked randomness). 4 new tests → 523 total.
- [x] **very_complex.png fidelity fix** — **done 2026-12-12**: rasterized-SVG diffing (rsvg-convert + PIL) showed default output RMSE ~75 with ~50% bad pixels. Root cause: `min_region_area` default 20 — `despeckle()` merged all components <20px (most of the 100 scattered shapes) and `min_poly_area` dropped their contours, leaving pixels unfilled. Verified preprocess/smoothing/recolor were NOT the cause (identical RMSE across passes; mode/median recolor no better). Lowered default to 4 across `EnhancedOptions`, CLI `--min-region-area`, MCP `min_region_area` + schema (autotune presets unchanged). Result: RMSE ~37, badpx ~42%, 2px stripes and small shapes preserved; logo/medium/icon outputs byte-identical (no sub-20px regions). 256 colors tested and rejected (worse: RMSE 47). 2 new tests → 535 total.
- [x] **Correctness pass (scorecard dimension)** — **done 2026-12-12**: fixture sweep (10 images × 15 flag combos, debug build) found no NaN/empty/malformed SVGs; static audit found and fixed 4 real bugs: (1) `generate_enhanced_svg_to_prec` grouped paths by color only → same-color paths with different gradients merged into one `<path>` and all but the first gradient were dropped — group key is now (color, gradient_id); (2) `stroke_only` paths didn't flush the pending fill group → merged fill `<path>` wrote after the stroke and painted over logo outlines — now flushes first; (3) empty `<g>` groups (all-degenerate contours) could be left unclosed → invalid SVG — closed on every flush path; (4) `kmeans_refine` convergence check ignored alpha → stale palette alpha + premature break; (5) `detect_color_space` Adobe APP14 transform mapping inverted (1=YCbCr not CMYK; only 2=YCCK is). 4 new regression tests → 531 total.
- [x] **Watershed segmentation (`--segmentation kmeans|watershed`)** — **done 2026-12-12**: ported svgar's `watershed.ts` to `src/watershed.rs` (plateau-aware gradient flood → border snap → outlier carve → modal-tone clustering). Wired via `EnhancedOptions.segmentation`/`SegmentationMode`, CLI `--segmentation` + `--watershed` shorthand, MCP `segmentation` param (all 5 touchpoints). Skips majority-vote smoothing like svgar. Measured very_complex: 2321 vs 3273 paths (−31%), 76KB vs 131KB; RMSE 42 vs 37 (fidelity tradeoff, kmeans stays default). 10 unit tests + CLI parse + integration + MCP schema → 555 total.
- [ ] **Cutout mode (`--cutout`)** — completes the parked "vtracer-style cutout hierarchy" item: trace the label map once (crack graph → shared boundary chains → face walk) so neighbours reuse exact border geometry; eliminates the hairline between independently traced regions.
- [ ] **Pre-trace adjustments (Illustrator Image Trace parity)** — `--color-mode color|grayscale|blackwhite`, `--brightness/--contrast/--saturation` (±100%). svgar's `adjust.ts` is a deterministic brightness→contrast→saturation stack; `blackwhite` binarizes via threshold/Otsu.
- [ ] **Fixed palette (`--palette "#hex,..."`)** — snap every pixel to the nearest palette entry, skip k-means entirely; preserves brand colors exactly. Useful for logos/icons.
- [ ] **Pixel-art mode (`--pixel-art`)** — skip preprocess/smoothing, midpoint contours on the integer grid, emit polygon paths (no Bézier fitting).
- [ ] **Otsu `--adaptive-threshold` for `--centerline`/blackwhite** — img2svg has `SmartThreshold`/Otsu in `image_filters/` but no CLI knob; svgar wires it as the centerline/B-W cutoff for uneven scans.
- [ ] **Negation flags `--no-preprocess` / `--no-recolor`** — needed once presets/autotune can enable these implicitly.
- [ ] **`--smooth-passes` knob** — majority-vote smoothing passes are hardcoded adaptive (4 graphics / 2 photos); expose as a CLI/MCP option.
- [ ] **Wire `gradient_error_threshold` through CLI/MCP** — exists on `EnhancedOptions` (default 50.0) but has no CLI flag or MCP param.
- [ ] **MCP `convert_image_data` + `get_image_info` tools** — base64 image → inline SVG without filesystem paths; dimensions + distinct color count without converting.
- [ ] **HTTP transport for the MCP server** — img2svg-mcp is stdio-only; svgar serves the same tools over Streamable HTTP for remote clients.
- [ ] **Golden-file SVG regression baseline** — unblocked by `--seed` (2026-12-12): svgar keeps `tests/__baseline__` fixture outputs for byte-identical regression checks; img2svg can now do the same with fixed seeds.
- [x] **Footprint / dependency / speed pass (v0.1.16)** — **done 2026-12-12**: (1) removed `rand` crate entirely — internal `SmallRng` (SplitMix64, Lemire multiply-high `gen_range`, `gen_f64`, `from_entropy` = time+counter+pid) in `enhanced_quantizer`; dropped `rand`, `rand_core`, `chacha20`, `getrandom`; (2) `image` pinned `default-features = false` + explicit codec list (bmp/dds/farbfeld/gif/ico/jpeg/png/pnm/tga/tiff/webp) — dropped `exr`, `qoi`, `lebe`, `half`, `bit_field`, `zune-inflate` for unadvertised formats; total crates 107→93 (55 normal deps); (3) speed: nearest-palette pixel mapping parallelized with rayon (order-preserving `unzip`, deterministic) and `edge_aware_smooth` no longer allocates a `Vec` per pixel per pass — `map_init` gives each worker a reusable vote buffer, passes parallelized (reads previous pass only). Release binary 2.32MB → 1.81MB (−22%). Seeded output still byte-identical; all 555 tests green.
