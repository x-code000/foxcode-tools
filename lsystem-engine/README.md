# Signed L-System Engine / محرك أنظمة L الموقعة

Fast Rust engine that scans signed L-system rules in a free group: letters A, B with inverses a, b, adjacent inverse letters cancel. It generates length sequences and the total cancellation amount, deduplicated. A foundation for generating sequences, conjectures/theorems, and combinatorial structures.

محرك Rust سريع يمسح قواعد أنظمة L الموقعة في زمرة حرة: الحرفان A وB ومضاداهما a وb، ويلغي الحرفان المتجاوران المتضادان. يولد سلاسل الأطوال ومقدار الإلغاء الكلي دون تكرار. لبنة أساسية لتوليد السلاسل والتخمينات والنظريات والبنى التوافقية.

## Build and run / البناء والتشغيل

```bash
rustc -O --edition 2021 lsystem_engine.rs -o lsystem_engine
./lsystem_engine > candidates.csv
```

Output columns: rule for A, rule for B, length sequence, cancellation amount.
أعمدة الخرج: قاعدة A، قاعدة B، سلسلة الأطوال، مقدار الإلغاء.

## Verification / التحقق

The Rust output was cross-checked against an independent Python implementation over the full scan (rule words of length 2-3 over ABab, 14 iterations): both produced exactly the same 127 deduplicated sequences with identical amounts.

قورن خرج Rust بتنفيذ Python مستقل على المسح الكامل: أنتج الاثنان السلاسل الـ127 نفسها دون تكرار وبمقادير إلغاء مطابقة.

## Next layers / الطبقات التالية

Deduplication under transforms, OEIS screening, held-out recurrence validation, cancellation-defect theory, and proof or refutation of generated conjectures.
