# Quad Engine

A fast Rust prototype converting between four representations: polynomial, companion matrix, signed L-system in a free group, and constraint recurrence with a deviation certificate.

## Build

```bash
rustc -O --edition 2021 quad_engine.rs -o quad_engine
```

## Usage

Coefficients from highest degree to constant, monic, degree 2 or 3.

```bash
./quad_engine 1 -3 1    # x^2 - 3x + 1
./quad_engine 1 1 -1    # x^2 + x - 1
./quad_engine 1 0 -2 1  # x^3 - 2x + 1
```

## Output

Polynomial, companion matrix, signed L-system rules, length sequence, cancellation amount, constraint recurrence, and deviation of lengths from the recurrence. Example x^2-3x+1: lengths 1,1,4,13,39,108,... with constant deviation 4, a phenomenon under study.

## Verification

Tested on x^2-3x+1 (lengths match the L-system paper), x^2+x-1 (Fibonacci lengths), and x^3-2x+1.
