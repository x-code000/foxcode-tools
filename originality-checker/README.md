# Originality Checker — فاحص الأصالة

Checks whether a mathematical idea or integer sequence is already known. It searches OEIS, arXiv (mathematics categories), Semantic Scholar (mathematics) and Crossref, ranks the closest results, and writes a Markdown report.

يتحقق هل فكرة رياضية أو سلسلة عددية معروفة أصلاً. يبحث في OEIS وarXiv (تصنيفات الرياضيات) وSemantic Scholar (الرياضيات) وCrossref، ويرتب أقرب النتائج، ويكتب تقريراً.

## Usage / الاستعمال

```bash
python3 originality_checker.py \
  --definition "Steiner quasigroup three element magma associativity density" \
  --keywords "Steiner quasigroup, magma identities" \
  --terms "9,72,183,384,669,1152,1755,2592" \
  --output report.md
```

Python 3.9+, standard library only, no API keys needed.

بايثون 3.9 فأعلى، مكتبة قياسية فقط، بلا مفاتيح.

## Honest limits / الحدود بصدق

This is a screening tool, not a proof of novelty. No match found is evidence, not certainty; the closest results must be read and judged by a human.

هذه أداة فرز لا إثبات جدة. عدم وجود مطابقة دليل لا يقين، وأقرب النتائج يجب أن تُقرأ ويُحكم عليها بشرياً.
