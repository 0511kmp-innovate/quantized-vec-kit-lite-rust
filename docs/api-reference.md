# API Reference

- **Pipeline:** Vector validation → quantizer → storage/index → search API
- **Verification Strategy:** Recall/error tests; persistence compatibility; latency benchmarks
- Every entrypoint validates finite numbers, bounded lengths, and returns explicit typed errors rather than crashing.
