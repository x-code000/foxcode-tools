# Higher-Dimensional Centers Engine

Weighted centers of higher-dimensional shapes, extending the polygon-centers
engine from 2D to 3D, 4D and 5D. Written in Rust, single file, no crates.

## Shapes

- `tetrahedron` — irregular tetrahedron in R3: (0,0,0), (5,0,0), (1,4,0), (2,1,6)
- `simplex4` — irregular 4-simplex in R4 (5 vertices)
- `simplex5` — irregular 5-simplex in R5 (6 vertices)
- `cube` — irregularly perturbed cube in R3 (8 vertices)
- `octahedron` — irregularly perturbed octahedron in R3 (6 vertices)

Perturbations are deterministic per vertex and per axis, breaking symmetry
(a symmetric cube would collapse every weighted center to the centroid).

## Method

Each vertex gets six positive features:

1. Opposite facet volume for simplices (Gram determinant / (d-1)!);
   for cube/octahedron, sum of 1/(1+distance) to the other vertices
2. Product of distances to the other vertices
3. Sum of distances
4. Sum of squared distances
5. Minimum distance
6. 1 + distance to the centroid

Weight `w = f1^p * f2^q * f3^r * f4^s * f5^t * f6^u` with exponents in
`[-N, N]`. The center is the weighted average of the vertices. Centers are
deduplicated by quantizing coordinates to 1e-9.

Known centers appear exactly: all exponents 0 gives the centroid, and
`p=1`, rest 0 gives the simplex incenter (weights = opposite facet volumes).
The program checks both are in the generated set.

## Usage

```bash
rustc -O -o higher_dim_centers main.rs
./higher_dim_centers 2              # all shapes, N=2
./higher_dim_centers 5 tetrahedron  # one shape
```

## Tested counts (2026-12-25)

| Shape | N | Generated | Unique |
|---|---|---|---|
| tetrahedron | 2 | 15,625 | 15,625 |
| simplex4 | 2 | 15,625 | 15,625 |
| simplex5 | 2 | 15,625 | 15,625 |
| cube | 2 | 15,625 | 15,625 |
| octahedron | 2 | 15,625 | 15,625 |
| tetrahedron | 5 | 1,771,561 | 1,771,561 |
| simplex4 | 5 | 1,771,561 | 1,770,858 |
| simplex5 | 5 | 1,771,561 | 1,771,537 |
| cube | 5 | 1,771,561 | 1,771,561 |
| octahedron | 5 | 1,771,561 | 1,771,561 |
| tetrahedron | 7 | 11,390,625 | 11,390,625 |

Centroid and incenter checks PASS for all simplices. Tetrahedron centroid
(2, 1.25, 1.5), incenter (1.792545, 1.276232, 1.081131), independently
verified in Python (facet areas 17.435596, 12.854960, 15.206906, 10.0;
unique count at N=2 matches exactly).

## Honesty note

Generated centers are weighted candidates. Novelty of any individual center
requires comparison with the tetrahedron/simplex center literature before
any claim. Count alone is not discovery.
