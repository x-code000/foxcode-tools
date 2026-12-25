# Quad Engine / المحرك الرباعي

A fast Rust prototype converting between four representations: polynomial, companion matrix, signed L-system in a free group, and constraint recurrence with a deviation certificate.

نموذج Rust سريع للتحويل بين أربعة تمثيلات: كثيرة الحدود، مصفوفة المرافق، نظام L الموقع في زمرة حرة، وقيد التكرار مع شهادة انحراف.

## Build / البناء

```bash
rustc -O --edition 2021 quad_engine.rs -o quad_engine
```

## Usage / الاستخدام

Coefficients from highest degree to constant, monic, degree 2 or 3.
المعاملات من أعلى درجة إلى الثابت، أحادية الحد الأعلى، درجة 2 أو 3.

```bash
./quad_engine 1 -3 1    # x^2 - 3x + 1
./quad_engine 1 1 -1    # x^2 + x - 1
./quad_engine 1 0 -2 1  # x^3 - 2x + 1
```

## Output / الخرج

Polynomial, companion matrix, signed L-system rules, length sequence, cancellation amount, constraint recurrence, and deviation of lengths from the recurrence. Example x^2-3x+1: lengths 1,1,4,13,39,108,... with constant deviation 4 from the recurrence, a phenomenon under study.

كثيرة الحدود، مصفوفة المرافق، قواعد L الموقعة، سلسلة الأطوال، مقدار الإلغاء، قيد التكرار، وانحراف الأطوال عنه. مثال x²−3x+1: الأطوال 1،1،4،13،39،108... بانحراف ثابت 4 عن التكرار، ظاهرة قيد الدراسة.

## Verification / التحقق

Tested on x^2-3x+1 (lengths match the L-system paper), x^2+x-1 (Fibonacci lengths), and x^3-2x+1.
اختُبر على الأمثلة الثلاثة أعلاه.
