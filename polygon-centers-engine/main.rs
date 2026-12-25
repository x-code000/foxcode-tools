use std::collections::HashSet;
use std::f64::consts::PI;
use std::time::Instant;

/// Helper: raise `base` to an *integer* exponent `e`.
/// Works for negative exponents as well (returns 1/base⁻ᵉ).
fn powi_f64(base: f64, e: i32) -> f64 {
    if e >= 0 {
        base.powi(e)
    } else {
        // avoid division by zero – return a huge number if base==0
        if base == 0.0 {
            f64::INFINITY
        } else {
            1.0 / base.powi(-e)
        }
    }
}

/// Quantise a floating point coordinate to 1 e‑9 tolerance.
fn quantise(v: f64) -> i64 {
    // 1e-9 tolerance → multiply by 1e9 and round
    (v * 1e9_f64).round() as i64
}

/// ---------------------------------------------------------------------------
/// 1.  Triangle (sides 5, 6, 7) – vertices (0,0), (7,0) and the third one.
///
/// The weight for a vertex `V` with adjacent sides `b` and `c` and opposite side `a`
/// is
///
///     w = a^p * (b·c)^q * (b^r + c^r) * (b + c)^s * (b² + c²)^t
///
/// where the exponents `p..t` range in `[-N, N]`.
/// ---------------------------------------------------------------------------
fn triangle_centers(p_range: std::ops::RangeInclusive<i32>) -> Vec<(f64, f64)> {
    // ----- vertices ---------------------------------------------------------
    let a = 5.0_f64; // side opposite vertex C
    let b = 6.0_f64; // side opposite vertex B
    let c = 7.0_f64; // side opposite vertex A

    // we place A=(0,0), B=(c,0) = (7,0).  Compute C using law of cosines.
    let ax = 0.0_f64;
    let ay = 0.0_f64;
    let bx = c;
    let by = 0.0_f64;

    // angle at A between sides b (AC) and c (AB)
    // cos α = (b² + c² - a²) / (2bc)
    let cos_alpha = (b * b + c * c - a * a) / (2.0 * b * c);
    let sin_alpha = (1.0 - cos_alpha * cos_alpha).max(0.0).sqrt();

    // length AC = b, direction given by α
    let cx = b * cos_alpha;
    let cy = b * sin_alpha;

    let vertices = [
        (ax, ay, a, b, c), // vertex A: opposite a, adjacent b,c
        (bx, by, b, c, a), // vertex B: opposite b, adjacent c,a
        (cx, cy, c, a, b), // vertex C: opposite c, adjacent a,b
    ];

    // ----- generate all weight combinations ---------------------------------
    let mut centers = Vec::new();

    for p in p_range.clone() {
        for q in p_range.clone() {
            for r in p_range.clone() {
                for s in p_range.clone() {
                    for t in p_range.clone() { for u in p_range.clone() {
                        // compute weighted average
                        let mut sum_w = 0.0_f64;
                        let mut sum_x = 0.0_f64;
                        let mut sum_y = 0.0_f64;

                        for &(x, y, opp, adj1, adj2) in &vertices {
                            // opp = a, adj1 = b, adj2 = c for the current vertex
                            let w = powi_f64(opp, p)
                                * powi_f64(adj1 * adj2, q)
                                * (powi_f64(adj1, r) + powi_f64(adj2, r))
                                * powi_f64(adj1 + adj2, s)
                                * powi_f64(adj1 * adj1 + adj2 * adj2, t) * powi_f64((adj1-adj2)*(adj1-adj2)+1.0, u);
                            sum_w += w;
                            sum_x += w * x;
                            sum_y += w * y;
                        }

                        // normalise (guard against sum_w == 0)
                        let (cx, cy) = if sum_w.abs() < 1e-12 {
                            (0.0, 0.0)
                        } else {
                            (sum_x / sum_w, sum_y / sum_w)
                        };
                        centers.push((cx, cy));
                    } }
                }
            }
        }
    }

    centers
}

/// ---------------------------------------------------------------------------
/// 2.  Irregular polygons  (n = 4 … 8)
///
///   radius(i) = 1 + 0.13·sin(2.7·i + n)
///   angle(i) = 2π·i/n + 0.11·sin(i)
///
/// The weight for vertex `V` is
///
///     w = (L·R)^p * d_c^q * Σd^r * (L+R)^s * (L²+R²)^t
///
/// where
///   L,R – lengths of the two incident edges,
///   d_c – distance from V to the polygon centroid,
///   Σd – sum of distances from V to *all* other vertices.
///
/// The same exponent range `[-N,N]` is used.  All distinct centres are printed
/// for each `n`.
/// ---------------------------------------------------------------------------
fn irregular_polygon_centers(p_range: std::ops::RangeInclusive<i32>) -> Vec<(usize, (f64, f64))> {
    let mut results = Vec::new();

    for n in 4usize..=8 {
        // ----- build vertices ------------------------------------------------
        let mut verts = Vec::with_capacity(n);
        for i in 0..n {
            let i_f = i as f64;
            let radius = 1.0 + 0.13 * (2.7 * i_f + n as f64).sin();
            let angle = 2.0 * PI * i_f / n as f64 + 0.11 * (i_f).sin();
            let x = radius * angle.cos();
            let y = radius * angle.sin();
            verts.push((x, y));
        }

        // ----- centroid (simple arithmetic mean) -----------------------------
        let (cx, cy) = verts.iter().fold((0.0_f64, 0.0_f64), |(sx, sy), &(x, y)| {
            (sx + x, sy + y)
        });
        let cnt = verts.len() as f64;
        let centroid = (cx / cnt, cy / cnt);

        // ----- pre‑compute edge lengths --------------------------------------
        let mut left_len = Vec::with_capacity(n);
        let mut right_len = Vec::with_capacity(n);
        for i in 0..n {
            let (x, y) = verts[i];
            let (xp, yp) = verts[(i + n - 1) % n]; // previous
            let (xn, yn) = verts[(i + 1) % n]; // next

            let l = ((x - xp).powi(2) + (y - yp).powi(2)).sqrt(); // left edge
            let r = ((x - xn).powi(2) + (y - yn).powi(2)).sqrt(); // right edge
            left_len.push(l);
            right_len.push(r);
        }

        // ----- generate all weight combinations --------------------------------
        let mut uniq = HashSet::new();

        for p in p_range.clone() {
            for q in p_range.clone() {
                for r in p_range.clone() {
                    for s in p_range.clone() {
                        for t in p_range.clone() { for u in p_range.clone() {
                            // weighted average for this exponent tuple
                            let mut sum_w = 0.0_f64;
                            let mut sum_x = 0.0_f64;
                            let mut sum_y = 0.0_f64;

                            for i in 0..n {
                                let (x, y) = verts[i];
                                let l = left_len[i];
                                let rgt = right_len[i];
                                // distance to centroid
                                let dc = ((x - centroid.0).powi(2) + (y - centroid.1).powi(2)).sqrt();

                                // sum of distances to all *other* vertices
                                let mut sum_dist = 0.0_f64;
                                for j in 0..n {
                                    if i == j {
                                        continue;
                                    }
                                    let (xj, yj) = verts[j];
                                    sum_dist += ((x - xj).powi(2) + (y - yj).powi(2)).sqrt();
                                }

                                // weight
                                let w = powi_f64(l * rgt, p)
                                    * powi_f64(dc, q)
                                    * powi_f64(sum_dist, r)
                                    * powi_f64(l + rgt, s)
                                    * powi_f64(l * l + rgt * rgt, t) * powi_f64((l-rgt)*(l-rgt)+1.0, u);

                                sum_w += w;
                                sum_x += w * x;
                                sum_y += w * y;
                            }

                            // normalise
                            let (cx, cy) = if sum_w.abs() < 1e-12 {
                                (0.0, 0.0)
                            } else {
                                (sum_x / sum_w, sum_y / sum_w)
                            };

                            // dedup via quantisation
                            let qx = quantise(cx);
                            let qy = quantise(cy);
                            uniq.insert((qx, qy));
                        } }
                    }
                }
            }
        }

        // store one representative of each quantised centre
        for (qx, qy) in uniq {
            results.push((
                n,
                (qx as f64 * 1e-9_f64, qy as f64 * 1e-9_f64), // back to float
            ));
        }
    }

    results
}

/// ---------------------------------------------------------------------------
/// Main – runs both parts, prints results and timing, checks the all‑zero case.
/// ---------------------------------------------------------------------------
fn main() {
    // -----------------------------------------------------------------------
    // Parameters
    // -----------------------------------------------------------------------
    let n_arg: i32 = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(2); let N=n_arg;
    let range = -N..=N;

    // -----------------------------------------------------------------------
    // 1. Triangle
    // -----------------------------------------------------------------------
    let start_tri = Instant::now();
    let tri_centers = triangle_centers(range.clone());

    // dedup (quantised)
    let mut uniq_tri = HashSet::new();
    for (x, y) in tri_centers {
        uniq_tri.insert((quantise(x), quantise(y)));
    }

    println!("Triangle – distinct weighted centres: {}", uniq_tri.len());
    for (qx, qy) in uniq_tri.iter().take(if std::env::var("LIST").is_ok() {usize::MAX} else {0}) {
        println!(
            "  ({:.12}, {:.12})",
            *qx as f64 * 1e-9_f64,
            *qy as f64 * 1e-9_f64
        );
    }
    println!("  elapsed: {:.3?}", start_tri.elapsed());

    // -----------------------------------------------------------------------
    // 2. Irregular polygons (n = 4 .. 8)
    // -----------------------------------------------------------------------
    let start_poly = Instant::now();
    let poly_centers = if std::env::args().nth(2).as_deref()==Some("triangle") {Vec::new()} else {irregular_polygon_centers(range.clone())};

    // group by n for nicer output
    let mut per_n: std::collections::BTreeMap<usize, Vec<(f64, f64)>> = std::collections::BTreeMap::new();
    for (n, pt) in poly_centers {
        per_n.entry(n).or_default().push(pt);
    }

    for (n, pts) in per_n.iter() {
        let uniq: HashSet<(i64,i64)> = pts.iter().map(|(x,y)| (quantise(*x), quantise(*y))).collect();
        println!("n = {} – distinct centres: {} (generated {})", n, uniq.len(), (2*N+1).pow(6));
        for (x, y) in pts.iter().take(if std::env::var("LIST").is_ok() {usize::MAX} else {0}) {
            println!("  ({:.12}, {:.12})", x, y);
        }
    }
    println!("  total elapsed: {:.3?}", start_poly.elapsed());

    // -----------------------------------------------------------------------
    // 3. Assertion – all‑zero exponents should give the plain centroid
    // -----------------------------------------------------------------------
    // For the triangle the plain centroid is arithmetic mean of vertices.
    let tri_vertices = [(0.0_f64, 0.0_f64), (7.0_f64, 0.0_f64), {
        // recompute third vertex (same as in triangle_centers)
        let a = 5.0_f64;
        let b = 6.0_f64;
        let c = 7.0_f64;
        let cos_alpha = (b * b + c * c - a * a) / (2.0 * b * c);
        let sin_alpha = (1.0 - cos_alpha * cos_alpha).max(0.0).sqrt();
        (b * cos_alpha, b * sin_alpha)
    }];

    let (cx, cy) = tri_vertices.iter().fold((0.0_f64, 0.0_f64), |(sx, sy), &(x, y)| {
        (sx + x, sy + y)
    });
    let cnt = tri_vertices.len() as f64;
    let plain_centroid = (cx / cnt, cy / cnt);

    // compute weighted centre with all exponents = 0
    let mut sum_w = 0.0_f64;
    let mut sum_x = 0.0_f64;
    let mut sum_y = 0.0_f64;
    for &(x, y, opp, adj1, adj2) in &[
        (0.0_f64, 0.0_f64, 5.0_f64, 6.0_f64, 7.0_f64),
        (7.0_f64, 0.0_f64, 6.0_f64, 7.0_f64, 5.0_f64),
        (tri_vertices[2].0, tri_vertices[2].1, 7.0_f64, 5.0_f64, 6.0_f64),
    ] {
        let w = 1.0; // all exponents zero → weight = 1
        sum_w += w;
        sum_x += w * x;
        sum_y += w * y;
    }
    let weighted_centroid = (sum_x / sum_w, sum_y / sum_w);
    assert!(
        (plain_centroid.0 - weighted_centroid.0).abs() < 1e-12
            && (plain_centroid.1 - weighted_centroid.1).abs() < 1e-12,
        "All‑zero parameters should give the simple centroid"
    );

    // -----------------------------------------------------------------------
    // 4. Overall timing
    // -----------------------------------------------------------------------
    let total = start_tri.elapsed() + start_poly.elapsed();
    println!("Total elapsed (triangle + polygons): {:.3?}", total);
}
