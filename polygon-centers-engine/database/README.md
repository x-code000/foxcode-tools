# Polygon centres database — قاعدة بيانات مراكز المضلعات

Exported centres database for the [Polygon Centers Engine](../README-en.md) ([بالعربية](../README-ar.md)).

قاعدة بيانات المراكز المصدّرة لمحرك مراكز المضلعات.

## Files / الملفات

- [`centers.csv`](centers.csv) — 79,995 unique centres for `n = 3..8` at exponent bound `N = 2`, with columns `shape,n_sides,exponent_N,p,q,r,s,t,u,x,y`. Here `(p,q,r,s,t,u)` is the integer exponent tuple and `(x,y)` is the deduplicated centre. / ‏79,995 مركزاً فريداً عند `n = 3..8` وحدّ الأس `N = 2`.
- [`summary.csv`](summary.csv) — per-shape counts for that export: 15,625 generated tuples for each `n = 3..8`, giving 1,870 unique triangle centres and 15,625 unique centres for each `n = 4..8`. / أعداد كل شكل في هذا التصدير.
- [`big_summary.csv`](big_summary.csv) — counts from the larger verified runs (2026-12-25): triangle at `N = 10` (85,766,121 generated, 3,678,592 unique) and polygons `n = 4..8` at `N = 5` (1,771,561 generated and unique for each `n`). / أعداد التشغيلات الأكبر المختبرة.
- [`export_centers_db.py`](export_centers_db.py) — the export script. / سكربت التصدير.

## Regenerating / إعادة التوليد

```sh
python3 export_centers_db.py 2
```

The script writes `centers.csv` and `summary.csv` next to itself, and also builds a SQLite database (`centers.sqlite`, not stored in this repository) with `centers` and `summary` tables. The exponent bound is an optional argument (default `N = 3`); `2` reproduces the committed export above.

يكتب السكربت `centers.csv` و`summary.csv` بجانبه، ويبني أيضاً قاعدة SQLite ‏(`centers.sqlite`، غير محفوظة في هذا المستودع). حدّ الأس وسيط اختياري (الافتراضي `N = 3`)، والقيمة `2` تعيد إنتاج التصدير المحفوظ هنا.
