# Permutation L-Statistic

## Definition

Encode a permutation by its adjacent comparisons: a rise is the letter A, a fall is its inverse a. Read the word in the free group, cancelling adjacent inverse pairs. The statistic is the total cancellation amount; the reduced length is also reported.

## Build and run

```bash
rustc -O --edition 2021 permutation_lstat.rs -o permutation_lstat
./permutation_lstat 4
```

## Verification

Tested for n=4: all 24 permutations printed. Identity and reverse have cancellation 0 and reduced length 3; all others cancellation 2, reduced length 1. This first definition is therefore very coarse and must be refined and checked against FindStat before any submission.
