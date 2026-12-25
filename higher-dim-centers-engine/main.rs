use std::collections::HashSet;
use std::env;
use std::time::Instant;

#[derive(Clone)]
struct Shape {
    name: &'static str,
    dim: usize,
    vertices: Vec<Vec<f64>>,
    is_simplex: bool,
}

fn factorial(n: usize) -> f64 {
    (1..=n).fold(1.0, |a, b| a * b as f64)
}

// determinant via Gaussian elimination (partial pivot)
fn determinant(mut m: Vec<Vec<f64>>) -> f64 {
    let n = m.len();
    if n == 0 {
        return 1.0;
    }
    let mut det = 1.0;
    for i in 0..n {
        // find pivot
        let mut pivot = i;
        while pivot < n && m[pivot][i].abs() < 1e-12 {
            pivot += 1;
        }
        if pivot == n {
            return 0.0;
        }
        if pivot != i {
            m.swap(pivot, i);
            det = -det;
        }
        let piv_val = m[i][i];
        det *= piv_val;
        if piv_val.abs() < 1e-12 {
            return 0.0;
        }
        for j in i + 1..n {
            let factor = m[j][i] / piv_val;
            for k in i..n {
                m[j][k] -= factor * m[i][k];
            }
        }
    }
    det
}

// volume of opposite facet for simplex vertex idx
fn opposite_facet_volume(vertices: &[Vec<f64>], idx: usize) -> f64 {
    let dim = vertices[0].len(); // ambient dimension == simplex dimension
    // collect facet vertices (all except idx)
    let mut facet: Vec<&Vec<f64>> = Vec::with_capacity(dim);
    for (i, v) in vertices.iter().enumerate() {
        if i != idx {
            facet.push(v);
        }
    }
    // choose first as base point
    let base = facet[0];
    // construct (dim-1) edge vectors
    let mut vectors: Vec<Vec<f64>> = Vec::with_capacity(dim - 1);
    for v in facet.iter().skip(1) {
        let vec: Vec<f64> = v.iter().zip(base.iter()).map(|(a, b)| a - b).collect();
        vectors.push(vec);
    }
    // Gram matrix (dim-1)x(dim-1)
    let mut gram = vec![vec![0.0; dim - 1]; dim - 1];
    for i in 0..dim - 1 {
        for j in 0..dim - 1 {
            gram[i][j] = vectors[i]
                .iter()
                .zip(vectors[j].iter())
                .map(|(a, b)| a * b)
                .sum::<f64>();
        }
    }
    let det = determinant(gram);
    if det < 0.0 {
        0.0
    } else {
        det.sqrt() / factorial(dim - 1)
    }
}

// Euclidean distance between two points
fn distance(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y) * (x - y))
        .sum::<f64>()
        .sqrt()
}

// centroid of a set of points
fn centroid(verts: &[Vec<f64>]) -> Vec<f64> {
    let dim = verts[0].len();
    let mut sum = vec![0.0; dim];
    for v in verts {
        for i in 0..dim {
            sum[i] += v[i];
        }
    }
    sum.iter_mut().for_each(|x| *x /= verts.len() as f64);
    sum
}

// generate shapes
fn get_shapes() -> Vec<Shape> {
    let tetrahedron = Shape {
        name: "tetrahedron",
        dim: 3,
        vertices: vec![
            vec![0.0, 0.0, 0.0],
            vec![5.0, 0.0, 0.0],
            vec![1.0, 4.0, 0.0],
            vec![2.0, 1.0, 6.0],
        ],
        is_simplex: true,
    };
    let simplex4 = Shape {
        name: "simplex4",
        dim: 4,
        vertices: vec![
            vec![0.0, 0.0, 0.0, 0.0],
            vec![1.0, 2.0, 0.0, 0.0],
            vec![0.0, 1.0, 3.0, 0.0],
            vec![2.0, 0.0, 1.0, 4.0],
            vec![1.0, 1.0, 1.0, 1.0],
        ],
        is_simplex: true,
    };
    let simplex5 = Shape {
        name: "simplex5",
        dim: 5,
        vertices: vec![
            vec![0.0, 0.0, 0.0, 0.0, 0.0],
            vec![1.0, 0.0, 2.0, 0.0, 0.0],
            vec![0.0, 1.0, 0.0, 3.0, 0.0],
            vec![0.0, 0.0, 1.0, 0.0, 4.0],
            vec![2.0, 2.0, 0.0, 0.0, 5.0],
            vec![1.0, 1.0, 1.0, 1.0, 1.0],
        ],
        is_simplex: true,
    };
    // irregular cube: unit cube corners with deterministic perturbations
    let mut cube_verts = Vec::new();
    for i in 0..8 {
        let x = if i & 1 == 0 { 0.0 } else { 1.0 };
        let y = if i & 2 == 0 { 0.0 } else { 1.0 };
        let z = if i & 4 == 0 { 0.0 } else { 1.0 };
        // per-vertex, per-axis perturbation breaks central symmetry
        let p = |axis: usize| {
            0.07 * (2.3 * i as f64 + 1.7 * axis as f64).sin()
                + 0.03 * (3.7 * i as f64 - 1.1 * axis as f64).cos()
        };
        cube_verts.push(vec![x + p(0), y + p(1), z + p(2)]);
    }
    let cube = Shape {
        name: "cube",
        dim: 3,
        vertices: cube_verts,
        is_simplex: false,
    };
    // irregular octahedron
    let mut octa = Vec::new();
    let radii = [1.0, 1.2, 0.9, 1.1, 1.3, 0.8];
    for i in 0..6 {
        let r = radii[i];
        let p = |axis: usize| {
            0.07 * (2.3 * i as f64 + 1.7 * axis as f64).sin()
                + 0.03 * (3.7 * i as f64 - 1.1 * axis as f64).cos()
        };
        let v = match i {
            0 => vec![r + p(0), p(1), p(2)],
            1 => vec![-r + p(0), p(1), p(2)],
            2 => vec![p(0), r + p(1), p(2)],
            3 => vec![p(0), -r + p(1), p(2)],
            4 => vec![p(0), p(1), r + p(2)],
            _ => vec![p(0), p(1), -r + p(2)],
        };
        octa.push(v);
    }
    let octahedron = Shape {
        name: "octahedron",
        dim: 3,
        vertices: octa,
        is_simplex: false,
    };
    vec![tetrahedron, simplex4, simplex5, cube, octahedron]
}

// compute all six features for each vertex
fn compute_features(shape: &Shape) -> Vec<[f64; 6]> {
    let vcnt = shape.vertices.len();
    let centroid = centroid(&shape.vertices);
    let mut feats = Vec::with_capacity(vcnt);
    for i in 0..vcnt {
        let vi = &shape.vertices[i];
        // f1
        let f1 = if shape.is_simplex {
            opposite_facet_volume(&shape.vertices, i)
        } else {
            // distinct from f6: sum of inverse shifted distances
            (0..vcnt)
                .filter(|&j| j != i)
                .map(|j| 1.0 / (1.0 + distance(vi, &shape.vertices[j])))
                .sum()
        };
        // distances to others
        let mut prod = 1.0;
        let mut sum = 0.0;
        let mut sum_sq = 0.0;
        let mut min_dist = f64::INFINITY;
        for j in 0..vcnt {
            if i == j {
                continue;
            }
            let d = distance(vi, &shape.vertices[j]);
            prod *= d;
            sum += d;
            sum_sq += d * d;
            if d < min_dist {
                min_dist = d;
            }
        }
        let f2 = prod;
        let f3 = sum;
        let f4 = sum_sq;
        let f5 = min_dist;
        let f6 = 1.0 + distance(vi, &centroid);
        feats.push([f1, f2, f3, f4, f5, f6]);
    }
    feats
}

// quantize a point to i64 vector with 1e-9 precision
fn quantize(point: &[f64]) -> Vec<i64> {
    point.iter().map(|x| (x * 1e9).round() as i64).collect()
}

// compute weighted center for given exponent tuple
fn weighted_center(
    verts: &[Vec<f64>],
    feats: &[[f64; 6]],
    exps: [i32; 6],
) -> Vec<f64> {
    let dim = verts[0].len();
    let mut sum_w = 0.0;
    let mut weighted = vec![0.0; dim];
    for (v, f) in verts.iter().zip(feats.iter()) {
        let mut w = 1.0;
        for k in 0..6 {
            let exp = exps[k] as f64;
            if exp != 0.0 {
                w *= f[k].powf(exp);
            }
        }
        sum_w += w;
        for d in 0..dim {
            weighted[d] += w * v[d];
        }
    }
    if sum_w == 0.0 {
        // fallback to centroid
        return centroid(verts);
    }
    for d in 0..dim {
        weighted[d] /= sum_w;
    }
    weighted
}

// check presence of a point in set
fn point_in_set(set: &HashSet<Vec<i64>>, point: &[f64]) -> bool {
    set.contains(&quantize(point))
}

// format a point for printing
fn fmt_point(p: &[f64]) -> String {
    let strs: Vec<String> = p.iter().map(|x| format!("{:.6}", x)).collect();
    format!("[{}]", strs.join(", "))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let n: i32 = if args.len() > 1 {
        args[1].parse().expect("Invalid N")
    } else {
        2
    };
    let filter_opt = if args.len() > 2 {
        Some(args[2].as_str())
    } else {
        None
    };
    let shapes = get_shapes();

    for shape in shapes.iter() {
        if let Some(f) = filter_opt {
            if shape.name != f {
                continue;
            }
        }
        let start = Instant::now();
        let feats = compute_features(shape);
        let mut unique: HashSet<Vec<i64>> = HashSet::new();

        let range = -n..=n;
        let mut count = 0usize;
        for p in range.clone() {
            for q in range.clone() {
                for r in range.clone() {
                    for s in range.clone() {
                        for t in range.clone() {
                            for u in range.clone() {
                                let center = weighted_center(&shape.vertices, &feats, [p, q, r, s, t, u]);
                                unique.insert(quantize(&center));
                                count += 1;
                            }
                        }
                    }
                }
            }
        }

        let elapsed = start.elapsed();
        println!(
            "Shape: {}, dim: {}, vertices: {}, generated: {}, unique: {}, elapsed: {:.3}s",
            shape.name,
            shape.dim,
            shape.vertices.len(),
            count,
            unique.len(),
            elapsed.as_secs_f64()
        );

        // checks for simplices
        if shape.is_simplex {
            // centroid (all exponents zero)
            let centroid_point = weighted_center(&shape.vertices, &feats, [0, 0, 0, 0, 0, 0]);
            let pass = point_in_set(&unique, &centroid_point);
            println!(
                "  Centroid check (exponents all 0): {}",
                if pass { "PASS" } else { "FAIL" }
            );
            // incenter (p=1, others 0)
            let incenter_point = weighted_center(&shape.vertices, &feats, [1, 0, 0, 0, 0, 0]);
            let pass_in = point_in_set(&unique, &incenter_point);
            println!(
                "  Incenter check (p=1, others 0): {}",
                if n < 1 {
                    "SKIP"
                } else if pass_in {
                    "PASS"
                } else {
                    "FAIL"
                }
            );

            if shape.name == "tetrahedron" {
                println!("  Centroid: {}", fmt_point(&centroid_point));
                println!("  Incenter: {}", fmt_point(&incenter_point));
            }
        }
    }
}
