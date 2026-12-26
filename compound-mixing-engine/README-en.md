# Compound Mixing Engine

Fast Rust search over compound mixes with ratios, using a compounds x properties matrix.
Mixing may create new properties and reduce side effects; this engine searches ratio space
before any laboratory work, so stronger future compute (Colab GPU, Nvidia) can scale it.

## Idea

Each compound is a row: two benefit properties and two risk properties.
A mix of 3 compounds with ratios summing to 1 blends properties linearly:
blended = r1*row1 + r2*row2 + r3*row3. The engine searches all triples and
all ratio grids (step 0.1, each ratio at least 0.1) after prefiltering the
top 40 compounds by individual benefit minus risk. Prefiltering is the speed
key: 100,000 synthetic compounds searched in about 94 ms locally.

## Five hypotheses in one program

Every program here tests several directions at once:

- H1: maximise benefit minus risk.
- H2: minimise risk, benefit weighted 0.5.
- H3: blended benefits closest to target 0.8 per dimension.
- H4: benefit minus risk plus synergy (shared minimum benefit across the three).
- H5: benefit minus risk plus diversity of benefit profile.

## Run

```bash
rustc -O main.rs -o compound_mixing
./compound_mixing              # built-in demo, 12 compounds
./compound_mixing sample.csv   # CSV: name,b1,b2,r1,r2
./compound_mixing --bench 100000
```

## Tested (2026-12-26)

Code written by Qwen3.8-27B via Groq (never GPT-OSS); manager fixed ratio
generation, a duplicated result type, and print formatting, then tested.
Demo: 220 triples x 36 ratio grids = 7,920 mixes per hypothesis.
Independent Python brute force reproduced the H1 best score 0.59 exactly.
CSV mode and `--bench 5000` (19 ms) and `--bench 100000` (94 ms) ran.

## Honest limits

Linear blending is an assumption, not chemistry: real synergy, antagonism,
toxicity, solubility and dose response are not modelled. Scores are search
rankings, not drug candidates. Prefiltering top 40 is a heuristic and can
miss mixes whose members look weak alone. Fixed 2 benefit + 2 risk columns.
Future scaling: batch the matrix on GPU (Colab/Nvidia), sparse property
matrices, beam search over larger mix sizes, and measured interaction data
before any claim.
