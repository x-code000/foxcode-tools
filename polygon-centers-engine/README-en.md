# Polygon Centers Engine

Rust engine generating millions of weighted triangle and polygon centers.
Six integer exponents (p,q,r,s,t,u) in [-N,N] define vertex weights;
centers are normalized weighted vertex averages, deduplicated at 1e-9.

Build: `rustc -O main.rs -o polygon_centers`
Run: `./polygon_centers 5` (triangle + n=4..8), `./polygon_centers 10 triangle`
Set `LIST=1` to print centers.

Verified results (2026-12-25):
- Triangle N=10: 3,678,592 unique centers (85,766,121 generated), ~20 s
- Polygon N=5: 1,771,561 unique centers for each n=4..8
- Independent Python check at N=2: 1,870 unique, matches Rust exactly

Note: generated centers are candidate weighted centers; novelty of any
individual center requires literature/ETC comparison.
