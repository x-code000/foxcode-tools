# Signed L-System Engine

Fast Rust engine scanning signed L-system rules in a free group: letters A, B with inverses a, b; adjacent inverse letters cancel. It generates length sequences and the total cancellation amount, deduplicated. A foundation for generating sequences, conjectures/theorems, and combinatorial structures.

## Build and run

```bash
rustc -O --edition 2021 lsystem_engine.rs -o lsystem_engine
./lsystem_engine > candidates.csv
```

Output columns: rule for A, rule for B, length sequence, cancellation amount.

## Verification

Cross-checked against an independent Python implementation over the full scan (rule words length 2-3 over ABab, 14 iterations): both produced exactly the same 127 deduplicated sequences with identical cancellation amounts.

## Next layers

Deduplication under transforms, OEIS screening, held-out recurrence validation, cancellation-amount theory, proof or refutation of generated conjectures.
