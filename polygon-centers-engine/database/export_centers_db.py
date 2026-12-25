import sys, csv, math, sqlite3, argparse, itertools

def triangle_vertices():
    a, b, c = 5.0, 6.0, 7.0
    A = (0.0, 0.0)
    B = (c, 0.0)                     # (7,0)
    # angle at A between sides b and c
    cos_alpha = (b * b + c * c - a * a) / (2.0 * b * c)
    sin_alpha = math.sqrt(max(0.0, 1.0 - cos_alpha * cos_alpha))
    C = (b * cos_alpha, b * sin_alpha)
    # store per‑vertex data: (x,y, opp, adj1, adj2)
    verts = [
        (A[0], A[1], a, b, c),   # vertex A
        (B[0], B[1], b, c, a),   # vertex B
        (C[0], C[1], c, a, b),   # vertex C
    ]
    return verts

def polygon_vertices(n):
    verts = []
    for i in range(n):
        radius = 1.0 + 0.13 * math.sin(2.7 * i + n)
        angle  = 2.0 * math.pi * i / n + 0.11 * math.sin(i)
        x = radius * math.cos(angle)
        y = radius * math.sin(angle)
        verts.append([x, y])
    # compute incident edge lengths L,R for each vertex
    Ls, Rs = [], []
    for i in range(n):
        x0, y0 = verts[i]
        x_prev, y_prev = verts[(i - 1) % n]
        x_next, y_next = verts[(i + 1) % n]
        L = math.hypot(x0 - x_prev, y0 - y_prev)
        R = math.hypot(x0 - x_next, y0 - y_next)
        Ls.append(L)
        Rs.append(R)
    # centroid of vertices
    mean_x = sum(v[0] for v in verts) / n
    mean_y = sum(v[1] for v in verts) / n
    # dc distances
    dcs = [math.hypot(v[0] - mean_x, v[1] - mean_y) for v in verts]
    # sum_dist to all other vertices
    sum_dists = []
    for i in range(n):
        xi, yi = verts[i]
        s = 0.0
        for j in range(n):
            if i == j:
                continue
            xj, yj = verts[j]
            s += math.hypot(xi - xj, yi - yj)
        sum_dists.append(s)
    # attach per‑vertex data
    for i in range(n):
        verts[i].extend([Ls[i], Rs[i], dcs[i], sum_dists[i]])  # now [x,y,L,R,dc,sum_dist]
    return verts

def precompute_powers(bases, N):
    """bases: list of base values for a vertex (len 6). Returns list of dicts per base."""
    power_tables = []
    exps = range(-N, N + 1)
    for base in bases:
        table = {e: (base ** e) if e != 0 else 1.0 for e in exps}
        power_tables.append(table)
    return power_tables

def precompute_adj_pow(adj1, adj2, N):
    exps = range(-N, N + 1)
    pow1 = {e: (adj1 ** e) if e != 0 else 1.0 for e in exps}
    pow2 = {e: (adj2 ** e) if e != 0 else 1.0 for e in exps}
    return pow1, pow2

def process_triangle(N, out_rows, summary):
    verts = triangle_vertices()
    generated = (2 * N + 1) ** 6
    uniq = {}
    for p, q, r, s, t, u in itertools.product(range(-N, N + 1), repeat=6):
        num = 0.0
        den = 0.0
        for (x, y, opp, adj1, adj2) in verts:
            # bases
            base1 = opp
            base2 = adj1 * adj2
            base4 = adj1 + adj2
            base5 = adj1 * adj1 + adj2 * adj2
            base6 = (adj1 - adj2) ** 2 + 1.0
            # pre‑computed powers
            w = (base1 ** p) * (base2 ** q) * (adj1 ** r + adj2 ** r) * (base4 ** s) * (base5 ** t) * (base6 ** u)
            num += w * x
            den += w
        if den == 0.0:
            continue
        cx = num / den
        cy = num / den  # same denominator, same weight for x and y (since y same as x in numerator? mistake)
        # correct y computation:
        num_y = 0.0
        for (x, y, opp, adj1, adj2) in verts:
            base1 = opp
            base2 = adj1 * adj2
            base4 = adj1 + adj2
            base5 = adj1 * adj1 + adj2 * adj2
            base6 = (adj1 - adj2) ** 2 + 1.0
            w = (base1 ** p) * (base2 ** q) * (adj1 ** r + adj2 ** r) * (base4 ** s) * (base5 ** t) * (base6 ** u)
            num_y += w * y
        cx = num / den
        cy = num_y / den
        key = (int(round(cx * 1e9)), int(round(cy * 1e9)))
        if key not in uniq:
            uniq[key] = (p, q, r, s, t, u, cx, cy)
    for (p, q, r, s, t, u, cx, cy) in uniq.values():
        out_rows.append(('triangle', 3, N, p, q, r, s, t, u, cx, cy))
    summary.append(('triangle', 3, N, generated, len(uniq)))

def process_polygon(N, n, out_rows, summary):
    verts = polygon_vertices(n)  # each entry: [x,y,L,R,dc,sum_dist]
    generated = (2 * N + 1) ** 6
    uniq = {}
    # pre‑compute power tables for each vertex
    vertex_data = []
    for v in verts:
        x, y, L, R, dc, sd = v
        bases = [
            L * R,          # base1
            dc,             # base2
            L + R,          # base4
            L * L + R * R,  # base5
            (L - R) ** 2 + 1.0  # base6
        ]
        pow_tables = precompute_powers(bases, N)
        sd_pow = {e: (sd ** e) if e != 0 else 1.0 for e in range(-N, N + 1)}
        vertex_data.append((x, y, pow_tables, sd_pow))
    for p, q, r, s, t, u in itertools.product(range(-N, N + 1), repeat=6):
        num_x = 0.0
        num_y = 0.0
        den = 0.0
        for (x, y, pow_tables, sd_pow) in vertex_data:
            b1 = pow_tables[0][p]   # (L*R)^p
            b2 = pow_tables[1][q]   # dc^q
            b3 = sd_pow[r]          # sum_dist^r
            b4 = pow_tables[2][s]   # (L+R)^s
            b5 = pow_tables[3][t]   # (L^2+R^2)^t
            b6 = pow_tables[4][u]   # ((L-R)^2+1)^u
            w = b1 * b2 * b3 * b4 * b5 * b6
            num_x += w * x
            num_y += w * y
            den += w
        if den == 0.0:
            continue
        cx = num_x / den
        cy = num_y / den
        key = (int(round(cx * 1e9)), int(round(cy * 1e9)))
        if key not in uniq:
            uniq[key] = (p, q, r, s, t, u, cx, cy)
    for (p, q, r, s, t, u, cx, cy) in uniq.values():
        out_rows.append(('polygon', n, N, p, q, r, s, t, u, cx, cy))
    summary.append(('polygon', n, N, generated, len(uniq)))

def write_csv(filename, rows, header):
    with open(filename, 'w', newline='') as f:
        writer = csv.writer(f)
        writer.writerow(header)
        writer.writerows(rows)

def write_sqlite(db_path, centers, summary):
    conn = sqlite3.connect(db_path)
    cur = conn.cursor()
    cur.execute('DROP TABLE IF EXISTS centers')
    cur.execute('DROP TABLE IF EXISTS summary')
    cur.execute('''
        CREATE TABLE centers (
            shape TEXT,
            n_sides INTEGER,
            exponent_N INTEGER,
            p INTEGER,
            q INTEGER,
            r INTEGER,
            s INTEGER,
            t INTEGER,
            u INTEGER,
            x REAL,
            y REAL
        )
    ''')
    cur.execute('''
        CREATE TABLE summary (
            shape TEXT,
            n_sides INTEGER,
            exponent_N INTEGER,
            generated INTEGER,
            unique_count INTEGER
        )
    ''')
    cur.executemany('INSERT INTO centers VALUES (?,?,?,?,?,?,?,?,?,?,?)', centers)
    cur.executemany('INSERT INTO summary VALUES (?,?,?,?,?)', summary)
    cur.execute('CREATE INDEX idx_centers_shape_n ON centers(shape, n_sides)')
    cur.execute('CREATE INDEX idx_summary_shape_n ON summary(shape, n_sides)')
    conn.commit()
    conn.close()

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('N', nargs='?', type=int, default=3, help='exponent range bound')
    args = parser.parse_args()
    N = args.N

    centers_rows = []
    summary_rows = []

    process_triangle(N, centers_rows, summary_rows)
    for n in range(4, 9):
        process_polygon(N, n, centers_rows, summary_rows)

    write_csv('centers.csv', centers_rows,
              ['shape', 'n_sides', 'exponent_N', 'p', 'q', 'r', 's', 't', 'u', 'x', 'y'])
    write_csv('summary.csv', summary_rows,
              ['shape', 'n_sides', 'exponent_N', 'generated', 'unique_count'])
    write_sqlite('centers.sqlite', centers_rows, summary_rows)

    # print counts
    for shape, n, Nval, gen, uniq in summary_rows:
        if n is None:
            print(f'{shape}: generated {gen}, unique {uniq}')
        else:
            print(f'{shape} n={n}: generated {gen}, unique {uniq}')

if __name__ == '__main__':
    main()

