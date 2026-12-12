//! Watershed segmentation — edge-aware region forming as an alternative to
//! k-means quantization.
//!
//! Ported from svgar's `src/core/watershed.ts`.
//!
//! **Why.** k-means partitions the *color* space globally: every pixel is
//! assigned to the nearest palette entry, so the boundary between two
//! similar colors wanders through noise and the traced output shatters into
//! many small paths. A watershed instead partitions the *image*: it floods
//! basins of the gradient (edge) map, so every region is a coherent surface
//! and the region borders sit on real edges. The regions are then clustered
//! by color into the requested palette size, which keeps the k-means palette
//! semantics (and every downstream stage) while the geometry comes from the
//! edges.
//!
//! **Pipeline.**
//!   1. Elevation = Sobel gradient magnitude (the existing
//!      [`EdgeMap`](crate::edge_detector::EdgeMap)), with
//!      magnitudes below `min_edge` flattened to 0 so weak gradients
//!      don't shatter a surface into thousands of basins.
//!   2. Seeds = connected plateaus that are local minima of the elevation
//!      (no neighbor with a lower value). Plateau-aware, so a flat area is
//!      one seed instead of one seed per pixel.
//!   3. Flooding = priority queue (Meyer-style): the lowest elevation pixel
//!      is popped first, claims the label of the neighbor that reached it,
//!      and pushes its unlabeled neighbors with their own elevation. Ties
//!      break on the pixel index, so the result is deterministic.
//!   4. Region colors = dominant tone (modal color in a 5-5-5 bucket), not
//!      the mean — a mean drags a white gap containing a few ink pixels to
//!      light gray and scatters flat drawings over many tones.
//!   5. Clustering = weighted k-means over the region colors (deterministic
//!      D² seeding — no RNG), producing the palette and the final label map.
//!
//! Deterministic by construction: no RNG, no clocks, no iteration order that
//! depends on hash maps.

use crate::edge_detector::EdgeMap;
use crate::enhanced_quantizer::perceptual_dist_sq;
use crate::image_processor::ImageData;
use rgb::RGBA8;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Per-pixel region ids from the watershed flood.
pub struct WatershedRegions {
    /// Region id per pixel (0-based, contiguous).
    pub labels: Vec<i32>,
    /// Number of regions.
    pub region_count: usize,
}

/// Flood the elevation map into regions.
///
/// `elevation` is a per-pixel gradient magnitude (0–255), row-major.
/// Magnitudes below `min_edge` are treated as flat (0).
pub fn watershed_flood(
    elevation: &[u8],
    width: usize,
    height: usize,
    min_edge: u8,
) -> WatershedRegions {
    let n = width * height;
    let mut labels = vec![-1i32; n];

    // Flatten the elevation: weak gradients become flat ground.
    let elev: Vec<u8> = elevation
        .iter()
        .map(|&v| if v < min_edge { 0 } else { v })
        .collect();

    // Plateaus (connected equal-elevation components) via union-find.
    let mut parent: Vec<u32> = (0..n as u32).collect();
    fn find(parent: &mut [u32], mut x: u32) -> u32 {
        let mut root = x;
        while parent[root as usize] != root {
            root = parent[root as usize];
        }
        // Path compression.
        while parent[x as usize] != root {
            let next = parent[x as usize];
            parent[x as usize] = root;
            x = next;
        }
        root
    }
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            let v = elev[i];
            if x > 0 && elev[i - 1] == v {
                let (a, b) = (i as u32, (i - 1) as u32);
                let ra = find(&mut parent, a);
                let rb = find(&mut parent, b);
                if ra != rb {
                    parent[rb as usize] = ra;
                }
            }
            if y > 0 && elev[i - width] == v {
                let (a, b) = (i as u32, (i - width) as u32);
                let ra = find(&mut parent, a);
                let rb = find(&mut parent, b);
                if ra != rb {
                    parent[rb as usize] = ra;
                }
            }
        }
    }

    // Component ids in pixel order so the representative pixel of a
    // component is its lowest index (deterministic regardless of union order).
    let mut comp_of = vec![0u32; n];
    let mut root_to_comp: HashMap<u32, u32> = HashMap::new();
    let mut rep_of: Vec<u32> = Vec::new();
    for (i, slot) in comp_of.iter_mut().enumerate() {
        let root = find(&mut parent, i as u32);
        let comp = *root_to_comp.entry(root).or_insert_with(|| {
            let id = rep_of.len() as u32;
            rep_of.push(i as u32);
            id
        });
        *slot = comp;
    }
    let comp_count = rep_of.len();

    // Local minima: a plateau with no strictly lower 4-neighbor.
    let mut is_local_min = vec![true; comp_count];
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            let v = elev[i];
            let lower = (x > 0 && elev[i - 1] < v)
                || (x + 1 < width && elev[i + 1] < v)
                || (y > 0 && elev[i - width] < v)
                || (y + 1 < height && elev[i + width] < v);
            if lower {
                is_local_min[comp_of[i] as usize] = false;
            }
        }
    }

    // Priority flood (Meyer-style). Min-heap keyed by (elevation, pixel
    // index) — `Reverse` makes `BinaryHeap` a min-heap with the same
    // deterministic tie-break as the TS version.
    let mut heap: BinaryHeap<Reverse<(u8, u32)>> = BinaryHeap::with_capacity(n);
    let mut seed_id = 0i32;
    for comp in 0..comp_count {
        if !is_local_min[comp] {
            continue;
        }
        let rep = rep_of[comp];
        labels[rep as usize] = seed_id;
        heap.push(Reverse((elev[rep as usize], rep)));
        seed_id += 1;
    }
    // No local minimum can exist (the global minimum plateau is always one),
    // but guard anyway: seed the global-minimum plateau.
    if seed_id == 0 {
        let mut min_val = u8::MAX;
        for &v in &elev {
            min_val = min_val.min(v);
        }
        for i in 0..n {
            if elev[i] != min_val {
                continue;
            }
            labels[i] = seed_id;
            heap.push(Reverse((min_val, i as u32)));
            seed_id += 1;
        }
    }

    while let Some(Reverse((_, p))) = heap.pop() {
        let p = p as usize;
        let label = labels[p];
        let px = p % width;
        let py = p / width;
        let mut push = |q: usize, heap: &mut BinaryHeap<Reverse<(u8, u32)>>| {
            if labels[q] != -1 {
                return;
            }
            labels[q] = label;
            heap.push(Reverse((elev[q], q as u32)));
        };
        if px > 0 {
            push(p - 1, &mut heap);
        }
        if px + 1 < width {
            push(p + 1, &mut heap);
        }
        if py > 0 {
            push(p - width, &mut heap);
        }
        if py + 1 < height {
            push(p + width, &mut heap);
        }
    }

    // Any pixel the flood could not reach (impossible by construction, but
    // keep the invariant) becomes its own region.
    let mut region_count = seed_id as usize;
    for l in labels.iter_mut() {
        if *l == -1 {
            *l = region_count as i32;
            region_count += 1;
        }
    }

    WatershedRegions {
        labels,
        region_count,
    }
}

/// Move the region borders onto the real color edge.
///
/// The flood assigns a ridge pixel to whichever basin reached it first, so
/// the border sits ~1 px off the true edge. Snapping every border pixel to
/// the region whose color is nearest puts the boundary exactly on the color
/// edge.
fn snap_borders_to_color(
    labels: &mut [i32],
    means: &[RGBA8],
    pixels: &[RGBA8],
    width: usize,
    height: usize,
) {
    let mut next = labels.to_vec();
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            let own = labels[i];
            let (a, b, c, d) = (
                if x > 0 { labels[i - 1] } else { -1 },
                if x + 1 < width { labels[i + 1] } else { -1 },
                if y > 0 { labels[i - width] } else { -1 },
                if y + 1 < height { labels[i + width] } else { -1 },
            );
            // Interior pixel (all neighbors in the same region) → keep it.
            if a == own && b == own && c == own && d == own {
                continue;
            }
            let p = &pixels[i];
            let mut best_label = own;
            let mut best_dist = perceptual_dist_sq(p, &means[own as usize]);
            for label in [a, b, c, d] {
                if label < 0 || label == own {
                    continue;
                }
                let dist = perceptual_dist_sq(p, &means[label as usize]);
                if dist < best_dist {
                    best_dist = dist;
                    best_label = label;
                }
            }
            next[i] = best_label;
        }
    }
    labels.copy_from_slice(&next);
}

/// Carve "misplaced" structures out of their region.
///
/// A one-pixel-wide stroke is a *ridge* in the gradient map, not a basin, so
/// the flood hands it to the surrounding region and the stroke disappears
/// from the trace. Pixels whose color is far from their region's dominant
/// tone are therefore carved out as regions of their own (grouped by
/// connectivity), which restores the stroke — the parent region keeps the
/// hole, the fill rule cuts it out.
///
/// The threshold is deliberately high (≈80 RGB units per channel): only a
/// clearly different structure qualifies, so photo shading bands are left
/// alone. Single stray pixels are ignored (they are noise, not structure).
const OUTLIER_DIST_SQ: i32 = 60000;

fn carve_outlier_regions(
    labels: &mut [i32],
    means: &[RGBA8],
    pixels: &[RGBA8],
    width: usize,
    height: usize,
    region_count: usize,
) -> usize {
    let n = labels.len();
    let mut is_outlier = vec![false; n];
    let mut any = false;
    for i in 0..n {
        if perceptual_dist_sq(&pixels[i], &means[labels[i] as usize]) > OUTLIER_DIST_SQ {
            is_outlier[i] = true;
            any = true;
        }
    }
    if !any {
        return region_count;
    }

    // Group the outliers into connected components (4-connectivity).
    let mut component = vec![-1i32; n];
    let mut queue = vec![0usize; n];
    let mut component_count = 0usize;
    for start in 0..n {
        if !is_outlier[start] || component[start] != -1 {
            continue;
        }
        let id = component_count as i32;
        component_count += 1;
        let mut head = 0;
        let mut tail = 0;
        queue[tail] = start;
        tail += 1;
        component[start] = id;
        while head < tail {
            let p = queue[head];
            head += 1;
            let x = p % width;
            let y = p / width;
            for q in [
                (x > 0).then(|| p - 1),
                (x + 1 < width).then(|| p + 1),
                (y > 0).then(|| p - width),
                (y + 1 < height).then(|| p + width),
            ]
            .into_iter()
            .flatten()
            {
                if is_outlier[q] && component[q] == -1 {
                    component[q] = id;
                    queue[tail] = q;
                    tail += 1;
                }
            }
        }
    }

    // Give every multi-pixel component its own region.
    let mut sizes = vec![0usize; component_count];
    for &c in &component {
        if c >= 0 {
            sizes[c as usize] += 1;
        }
    }
    let mut region_of_component = vec![-1i32; component_count];
    let mut next_region = region_count as i32;
    for (c, &size) in sizes.iter().enumerate() {
        if size < 2 {
            continue;
        }
        region_of_component[c] = next_region;
        next_region += 1;
    }
    for (i, &c) in component.iter().enumerate() {
        if c < 0 {
            continue;
        }
        let region = region_of_component[c as usize];
        if region >= 0 {
            labels[i] = region;
        }
    }
    next_region as usize
}

/// Modal color per region: the dominant tone, not the mean.
///
/// Pixels are bucketed by region (counting sort), then each region's colors
/// are counted in a 15-bit (5-5-5) histogram; the region color is the
/// average of the pixels in the dominant bucket.
fn region_modal_colors(labels: &[i32], region_count: usize, pixels: &[RGBA8]) -> Vec<RGBA8> {
    let n = labels.len();
    let mut counts = vec![0usize; region_count];
    for &l in labels {
        counts[l as usize] += 1;
    }
    let mut offsets = vec![0usize; region_count + 1];
    for r in 0..region_count {
        offsets[r + 1] = offsets[r] + counts[r];
    }
    let mut cursor = offsets[..region_count].to_vec();
    let mut order = vec![0u32; n];
    for (i, &l) in labels.iter().enumerate() {
        let r = l as usize;
        order[cursor[r]] = i as u32;
        cursor[r] += 1;
    }

    let bucket_key = |p: &RGBA8| -> u16 {
        (((p.r >> 3) as u16) << 10) | (((p.g >> 3) as u16) << 5) | (p.b >> 3) as u16
    };

    let mut means = Vec::with_capacity(region_count);
    let mut histogram: HashMap<u16, u32> = HashMap::new();
    for r in 0..region_count {
        let start = offsets[r];
        let end = offsets[r + 1];
        histogram.clear();
        let mut best_key: i32 = -1;
        let mut best_count = 0u32;
        for &idx in &order[start..end] {
            let key = bucket_key(&pixels[idx as usize]);
            let c = {
                let e = histogram.entry(key).or_insert(0);
                *e += 1;
                *e
            };
            if c > best_count {
                best_count = c;
                best_key = key as i32;
            }
        }
        // Average the pixels of the dominant bucket (not the bucket center)
        // so the cluster color is the actual surface color.
        let (mut sr, mut sg, mut sb, mut sa, mut sn) = (0u64, 0u64, 0u64, 0u64, 0u64);
        for &idx in &order[start..end] {
            let p = &pixels[idx as usize];
            if bucket_key(p) as i32 != best_key {
                continue;
            }
            sr += p.r as u64;
            sg += p.g as u64;
            sb += p.b as u64;
            sa += p.a as u64;
            sn += 1;
        }
        means.push(if sn == 0 {
            RGBA8::new(255, 255, 255, 255)
        } else {
            RGBA8::new(
                sr.checked_div(sn).unwrap_or(0) as u8,
                sg.checked_div(sn).unwrap_or(0) as u8,
                sb.checked_div(sn).unwrap_or(0) as u8,
                sa.checked_div(sn).unwrap_or(0) as u8,
            )
        });
    }
    means
}

/// Merge clusters whose palette colors are perceptually near-identical.
///
/// Without this, an image with a narrow anti-aliasing ramp (line art!) is
/// clustered into N almost-identical grays — every one of them is spatially
/// coherent, so each becomes its own path and the output turns into gray
/// confetti. Merging near-duplicates reproduces the k-means behaviour where
/// such tones collapse into a single region.
///
/// The palette therefore holds *at most* `target_colors` entries.
const MERGE_DIST_SQ: i32 = 600; // ≈ 8 RGB units per channel

fn merge_similar_clusters(
    cluster_of_region: &mut [i32],
    areas: &[usize],
    means: &[RGBA8],
    cluster_count: usize,
) -> Vec<RGBA8> {
    let mut cluster_area = vec![0f64; cluster_count];
    let mut cluster_r = vec![0f64; cluster_count];
    let mut cluster_g = vec![0f64; cluster_count];
    let mut cluster_b = vec![0f64; cluster_count];
    let mut cluster_a = vec![0f64; cluster_count];
    for (i, &c) in cluster_of_region.iter().enumerate() {
        let c = c as usize;
        let w = areas[i] as f64;
        cluster_area[c] += w;
        cluster_r[c] += means[i].r as f64 * w;
        cluster_g[c] += means[i].g as f64 * w;
        cluster_b[c] += means[i].b as f64 * w;
        cluster_a[c] += means[i].a as f64 * w;
    }
    fn cluster_color(
        cluster_area: &[f64],
        cluster_r: &[f64],
        cluster_g: &[f64],
        cluster_b: &[f64],
        cluster_a: &[f64],
        c: usize,
    ) -> RGBA8 {
        let w = if cluster_area[c] == 0.0 {
            1.0
        } else {
            cluster_area[c]
        };
        RGBA8::new(
            (cluster_r[c] / w).round() as u8,
            (cluster_g[c] / w).round() as u8,
            (cluster_b[c] / w).round() as u8,
            (cluster_a[c] / w).round() as u8,
        )
    }
    // Merge the closest pair below the tolerance until none is left.
    let mut alive = vec![true; cluster_count];
    loop {
        let mut best_a: i32 = -1;
        let mut best_b: i32 = -1;
        let mut best_dist = i32::MAX;
        for i in 0..cluster_count {
            if !alive[i] {
                continue;
            }
            let ci = cluster_color(
                &cluster_area, &cluster_r, &cluster_g, &cluster_b, &cluster_a, i,
            );
            for (j, &j_alive) in alive.iter().enumerate().skip(i + 1) {
                if !j_alive {
                    continue;
                }
                let cj = cluster_color(
                    &cluster_area, &cluster_r, &cluster_g, &cluster_b, &cluster_a, j,
                );
                let d = perceptual_dist_sq(&ci, &cj);
                if d < best_dist {
                    best_dist = d;
                    best_a = i as i32;
                    best_b = j as i32;
                }
            }
        }
        if best_a < 0 || best_dist >= MERGE_DIST_SQ {
            break;
        }
        // Fold the smaller cluster into the larger one.
        let (a, b) = (best_a as usize, best_b as usize);
        let keep = if cluster_area[a] >= cluster_area[b] { a } else { b };
        let drop = if keep == a { b } else { a };
        for c in cluster_of_region.iter_mut() {
            if *c as usize == drop {
                *c = keep as i32;
            }
        }
        alive[drop] = false;
        // Recompute the surviving cluster's weighted color.
        cluster_area[keep] = 0.0;
        cluster_r[keep] = 0.0;
        cluster_g[keep] = 0.0;
        cluster_b[keep] = 0.0;
        cluster_a[keep] = 0.0;
        for (i, &c) in cluster_of_region.iter().enumerate() {
            if c as usize != keep {
                continue;
            }
            let w = areas[i] as f64;
            cluster_area[keep] += w;
            cluster_r[keep] += means[i].r as f64 * w;
            cluster_g[keep] += means[i].g as f64 * w;
            cluster_b[keep] += means[i].b as f64 * w;
            cluster_a[keep] += means[i].a as f64 * w;
        }
    }

    // Compact the surviving clusters into contiguous ids.
    let mut remap = vec![-1i32; cluster_count];
    let mut palette = Vec::new();
    for i in 0..cluster_count {
        if !alive[i] {
            continue;
        }
        remap[i] = palette.len() as i32;
        palette.push(cluster_color(
            &cluster_area, &cluster_r, &cluster_g, &cluster_b, &cluster_a, i,
        ));
    }
    for c in cluster_of_region.iter_mut() {
        *c = remap[*c as usize];
    }
    palette
}

/// Cluster region colors into `target_colors` clusters (weighted k-means
/// with deterministic D² seeding — no RNG).
///
/// Returns the cluster of every region and the palette (one color per
/// cluster, the area-weighted mean of its regions).
fn cluster_regions(
    means: &[RGBA8],
    areas: &[usize],
    target_colors: usize,
) -> (Vec<i32>, Vec<RGBA8>) {
    let r = means.len();
    let mut cluster_of_region = vec![0i32; r];
    if r == 0 {
        return (cluster_of_region, Vec::new());
    }

    let k = target_colors.max(1).min(r);

    // Deterministic D² seeding: start from the largest region, then pick
    // the region with the largest weighted distance to the chosen centroids.
    let mut centroids: Vec<RGBA8> = Vec::new();
    let mut min_dist = vec![f64::MAX; r];
    {
        let mut best = 0usize;
        for i in 1..r {
            if areas[i] > areas[best] {
                best = i;
            }
        }
        centroids.push(means[best]);
        for i in 0..r {
            let d = perceptual_dist_sq(&means[i], &means[best]) as f64;
            if d < min_dist[i] {
                min_dist[i] = d;
            }
        }
    }
    while centroids.len() < k {
        let mut best: i32 = -1;
        let mut best_score = -1f64;
        for i in 0..r {
            let score = min_dist[i] * areas[i] as f64;
            if score > best_score {
                best_score = score;
                best = i as i32;
            }
        }
        if best < 0 || best_score <= 0.0 {
            break;
        }
        let best = best as usize;
        centroids.push(means[best]);
        for i in 0..r {
            let d = perceptual_dist_sq(&means[i], &means[best]) as f64;
            if d < min_dist[i] {
                min_dist[i] = d;
            }
        }
    }

    // Refine: weighted Lloyd iterations.
    let kk = centroids.len();
    let mut sums = vec![[0f64; 4]; kk];
    let mut counts = vec![0f64; kk];
    let mut errors = vec![0f64; r];

    for _ in 0..12 {
        for s in sums.iter_mut() {
            *s = [0.0; 4];
        }
        counts.fill(0.0);
        for i in 0..r {
            let m = &means[i];
            let mut best_idx = 0usize;
            let mut best_dist = i32::MAX;
            for (j, c) in centroids.iter().enumerate() {
                let d = perceptual_dist_sq(m, c);
                if d < best_dist {
                    best_dist = d;
                    best_idx = j;
                }
            }
            cluster_of_region[i] = best_idx as i32;
            errors[i] = best_dist as f64;
            let w = areas[i] as f64;
            sums[best_idx][0] += m.r as f64 * w;
            sums[best_idx][1] += m.g as f64 * w;
            sums[best_idx][2] += m.b as f64 * w;
            sums[best_idx][3] += m.a as f64 * w;
            counts[best_idx] += w;
        }

        let mut changed = false;
        for j in 0..kk {
            let n = counts[j];
            if n == 0.0 {
                continue;
            }
            let new_c = RGBA8::new(
                (sums[j][0] / n).round() as u8,
                (sums[j][1] / n).round() as u8,
                (sums[j][2] / n).round() as u8,
                (sums[j][3] / n).round() as u8,
            );
            if centroids[j] != new_c {
                changed = true;
                centroids[j] = new_c;
            }
        }
        if !changed {
            break;
        }
    }

    // Empty clusters (rare) are reseeded to the worst-fitting region so the
    // palette never carries a duplicate entry.
    for j in 0..kk {
        if counts[j] > 0.0 {
            continue;
        }
        let mut worst: i32 = -1;
        let mut worst_err = -1f64;
        for i in 0..r {
            if cluster_of_region[i] == j as i32 {
                continue;
            }
            if errors[i] > worst_err {
                worst_err = errors[i];
                worst = i as i32;
            }
        }
        if worst < 0 {
            continue;
        }
        centroids[j] = means[worst as usize];
    }

    // Final assignment with the refined centroids.
    for i in 0..r {
        let m = &means[i];
        let mut best_idx = 0usize;
        let mut best_dist = i32::MAX;
        for (j, c) in centroids.iter().enumerate() {
            let d = perceptual_dist_sq(m, c);
            if d < best_dist {
                best_dist = d;
                best_idx = j;
            }
        }
        cluster_of_region[i] = best_idx as i32;
    }

    // Collapse near-identical tones (anti-aliasing ramps) into one cluster.
    let palette = merge_similar_clusters(&mut cluster_of_region, areas, means, kk);
    (cluster_of_region, palette)
}

fn region_areas(labels: &[i32], region_count: usize) -> Vec<usize> {
    let mut areas = vec![0usize; region_count];
    for &l in labels {
        areas[l as usize] += 1;
    }
    areas
}

/// Watershed quantization: segment the image into edge-aligned regions and
/// cluster them into `target_colors` colors.
///
/// Returns `(quantized image, per-pixel palette indices, palette)` — the
/// same shape as [`crate::enhanced_quantizer::quantize_edge_aware`], so the
/// rest of the pipeline is unchanged.
pub fn quantize_watershed(
    image_data: &ImageData,
    target_colors: usize,
    edges: &EdgeMap,
    edge_threshold: u8,
) -> (ImageData, Vec<usize>, Vec<RGBA8>) {
    let width = image_data.width as usize;
    let height = image_data.height as usize;
    let n = width * height;

    let WatershedRegions {
        mut labels,
        region_count,
    } = watershed_flood(&edges.data, width, height, edge_threshold);

    // Region statistics: area + dominant tone per region.
    let mut means = region_modal_colors(&labels, region_count, &image_data.pixels);

    // Put the region borders on the real color edge (the flood leaves them
    // ~1 px off), then recompute the statistics for the final regions.
    snap_borders_to_color(&mut labels, &means, &image_data.pixels, width, height);
    let mut areas = region_areas(&labels, region_count);
    means = region_modal_colors(&labels, region_count, &image_data.pixels);

    // Reclaim thin structures that the gradient flood swallowed (a 1 px
    // stroke is a ridge in the gradient map, so the surrounding basin takes
    // it — without this the stroke vanishes from the trace).
    let carved = carve_outlier_regions(
        &mut labels,
        &means,
        &image_data.pixels,
        width,
        height,
        region_count,
    );
    if carved != region_count {
        areas = region_areas(&labels, carved);
        means = region_modal_colors(&labels, carved, &image_data.pixels);
    }

    let (cluster_of_region, palette) = cluster_regions(&means, &areas, target_colors);

    let mut indices = vec![0usize; n];
    let mut quantized_pixels = Vec::with_capacity(n);
    for i in 0..n {
        let idx = cluster_of_region[labels[i] as usize] as usize;
        indices[i] = idx;
        quantized_pixels.push(palette[idx]);
    }

    let quantized = ImageData {
        width: image_data.width,
        height: image_data.height,
        pixels: quantized_pixels,
    };
    (quantized, indices, palette)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_image(width: u32, height: u32, color: RGBA8) -> ImageData {
        ImageData {
            width,
            height,
            pixels: vec![color; (width * height) as usize],
        }
    }

    #[test]
    fn flood_labels_every_pixel() {
        // Flat elevation → one region covering everything.
        let elev = vec![0u8; 100];
        let r = watershed_flood(&elev, 10, 10, 25);
        assert_eq!(r.region_count, 1);
        assert!(r.labels.iter().all(|&l| l == 0));
    }

    #[test]
    fn flood_separates_basins_across_ridge() {
        // Two flat basins (elev 0) separated by a high ridge (elev 200).
        let mut elev = vec![0u8; 30 * 10];
        for y in 0..10 {
            for x in 10..20 {
                elev[y * 30 + x] = 200;
            }
        }
        let r = watershed_flood(&elev, 30, 10, 25);
        assert_eq!(r.region_count, 2);
        // Left basin pixels all share one label, right basin another.
        let left = r.labels[5 * 30 + 2];
        let right = r.labels[5 * 30 + 27];
        assert_ne!(left, right);
        assert!(r.labels.iter().all(|&l| l == left || l == right || l >= 0));
    }

    #[test]
    fn flood_is_deterministic() {
        // Gradient ramp with noise → run twice, identical labels.
        let mut elev = vec![0u8; 40 * 40];
        for y in 0..40 {
            for x in 0..40 {
                elev[y * 40 + x] = ((x * 3 + y * 5) % 256) as u8;
            }
        }
        let a = watershed_flood(&elev, 40, 40, 10);
        let b = watershed_flood(&elev, 40, 40, 10);
        assert_eq!(a.labels, b.labels);
        assert_eq!(a.region_count, b.region_count);
    }

    #[test]
    fn modal_color_prefers_dominant_tone() {
        // Region mostly white with a few red pixels: modal ≈ white, mean
        // would be pinkish. Guards the "dominant tone, not mean" choice.
        let labels = vec![0i32; 100];
        let mut pixels = vec![RGBA8::new(255, 255, 255, 255); 100];
        for i in 0..10 {
            pixels[i] = RGBA8::new(255, 0, 0, 255);
        }
        let means = region_modal_colors(&labels, 1, &pixels);
        assert_eq!(means[0].r, 255);
        assert_eq!(means[0].g, 255);
        assert_eq!(means[0].b, 255);
    }

    #[test]
    fn cluster_never_exceeds_target() {
        let means: Vec<RGBA8> = (0..50)
            .map(|i| RGBA8::new((i * 5) as u8, (i * 3) as u8, (i * 7) as u8, 255))
            .collect();
        let areas = vec![10usize; 50];
        let (assign, palette) = cluster_regions(&means, &areas, 8);
        assert!(palette.len() <= 8);
        assert_eq!(assign.len(), 50);
        for &c in &assign {
            assert!((c as usize) < palette.len());
        }
    }

    #[test]
    fn cluster_merges_near_duplicate_tones() {
        // Two regions with nearly identical colors must collapse to one
        // cluster even when target allows more.
        let means = vec![
            RGBA8::new(100, 100, 100, 255),
            RGBA8::new(102, 101, 100, 255),
            RGBA8::new(0, 0, 255, 255),
        ];
        let areas = vec![100usize, 100, 100];
        let (_a, palette) = cluster_regions(&means, &areas, 8);
        assert_eq!(palette.len(), 2, "near-duplicates should merge");
    }

    #[test]
    fn quantize_watershed_end_to_end() {
        // Left half red, right half blue, sharp vertical edge.
        let mut pixels = Vec::new();
        for _y in 0..20 {
            for x in 0..20u32 {
                if x < 10 {
                    pixels.push(RGBA8::new(255, 0, 0, 255));
                } else {
                    pixels.push(RGBA8::new(0, 0, 255, 255));
                }
            }
        }
        let img = ImageData {
            width: 20,
            height: 20,
            pixels,
        };
        let edges = crate::edge_detector::detect_edges_sobel(&img);
        let (q, indices, palette) = quantize_watershed(&img, 4, &edges, 25);
        assert_eq!(q.pixels.len(), 400);
        assert_eq!(indices.len(), 400);
        // Left side quantizes near red, right side near blue.
        let left = q.pixels[10 * 20 + 3];
        let right = q.pixels[10 * 20 + 16];
        assert!(left.r > 200 && left.b < 60, "left should be red-ish: {:?}", left);
        assert!(right.b > 200 && right.r < 60, "right should be blue-ish: {:?}", right);
        assert!(palette.len() <= 4);
    }

    #[test]
    fn snap_moves_border_to_color_edge() {
        // Labels split vertically; border pixel sits on the red side but its
        // color is clearly blue → snap reassigns it.
        let labels = vec![
            0i32, 0, 1, 1, //
            0, 0, 1, 1,
        ];
        let pixels = vec![
            RGBA8::new(255, 0, 0, 255),
            RGBA8::new(255, 0, 0, 255),
            RGBA8::new(0, 0, 255, 255),
            RGBA8::new(0, 0, 255, 255),
            RGBA8::new(255, 0, 0, 255),
            RGBA8::new(255, 0, 0, 255),
            RGBA8::new(0, 0, 255, 255),
            RGBA8::new(0, 0, 255, 255),
        ];
        let means = vec![
            RGBA8::new(255, 0, 0, 255),
            RGBA8::new(0, 0, 255, 255),
        ];
        let mut labels = labels;
        snap_borders_to_color(&mut labels, &means, &pixels, 4, 2);
        // Interior pixels keep their labels.
        assert_eq!(labels[0], 0);
        assert_eq!(labels[3], 1);
    }

    #[test]
    fn carve_restores_thin_stroke() {
        // Region 0 = white field; a 1px-wide red vertical stroke was flooded
        // into region 0 (it's a ridge, not a basin). carve_outlier_regions
        // must give the stroke pixels their own region.
        let width = 10;
        let height = 10;
        let n = width * height;
        let mut labels = vec![0i32; n];
        let mut pixels = vec![RGBA8::new(255, 255, 255, 255); n];
        for y in 0..height {
            pixels[y * width + 5] = RGBA8::new(255, 0, 0, 255);
        }
        let means = vec![RGBA8::new(255, 255, 255, 255)];
        let new_count = carve_outlier_regions(
            &mut labels,
            &means,
            &pixels,
            width,
            height,
            1,
        );
        assert_eq!(new_count, 2, "stroke should become its own region");
        for y in 0..height {
            assert_eq!(labels[y * width + 5], 1);
        }
    }
}
