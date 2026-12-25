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


## Database

The [`database/`](database/) folder contains the exported centres database:

- [`centers.csv`](database/centers.csv) — 79,995 unique centres for `n = 3..8` at exponent bound `N = 2`, with columns `shape,n_sides,exponent_N,p,q,r,s,t,u,x,y`. Here `(p,q,r,s,t,u)` is the integer exponent tuple and `(x,y)` is the deduplicated centre.
- [`summary.csv`](database/summary.csv) — per-shape counts for that export: 15,625 generated tuples for each `n = 3..8`, giving 1,870 unique triangle centres and 15,625 unique centres for each `n = 4..8`.
- [`big_summary.csv`](database/big_summary.csv) — counts from the larger verified runs (2026-12-25): triangle at `N = 10` (85,766,121 generated, 3,678,592 unique) and polygons `n = 4..8` at `N = 5` (1,771,561 generated and unique for each `n`).
- [`export_centers_db.py`](database/export_centers_db.py) — the export script. It writes `centers.csv` and `summary.csv` next to itself, and also builds a SQLite database (`centers.sqlite`, not stored in this repository) with `centers` and `summary` tables. It takes the exponent bound as an optional argument (default `N = 3`), so run `python3 database/export_centers_db.py 2` to reproduce the committed `N = 2` export.
