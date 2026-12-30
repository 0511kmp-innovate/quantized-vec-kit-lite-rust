# Contributing — Scalar-Quantized Int8 Vector Index

1. Preserve strict DAG layering across:
1. **Stage 1 — Vector validation**
2. **Stage 2 — quantizer**
3. **Stage 3 — storage/index**
4. **Stage 4 — search API**
2. Run `cargo test` with zero compiler warnings before submitting PRs.
