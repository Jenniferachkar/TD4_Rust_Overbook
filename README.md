# High-Performance Order Book (Rust)

Goal: squeeze hot-path latency below a nanosecond for best bid/ask, spread, and updates.

## Optimization Logic (What and Why)
- **O(1) best bid/ask lookups:** `HashMap` for storage + `BinaryHeap` per side. We keep heaps for price discovery and lazily discard stale tops; best bid/ask reads are constant-time.
- **Avoid duplicate heap pushes:** On rewrites we only push new prices; rewrites don’t bloat heaps, keeping refresh cheap.
- **Pre-allocation:** Maps/heaps start with capacity to dodge rehash/realloc in bursts.
- **Batch timing:** Bench harness measures ops in batches to hide stopwatch overhead and surface true inner-loop cost.
- **Branch-light hot path:** Early returns on zero quantity, minimal control flow, and cached best prices reduce mispredicts and cache misses.

## Layout
- `src/main.rs` – Runs benchmarks.
- `src/interfaces.rs` – `OrderBook` trait and shared types.
- `src/orderbook.rs` – Optimized implementation (hash map + heaps + lazy deletion).
- `src/benchmarks.rs` – Batched micro-benchmarks with percentile reporting.

## Runbook
1. Build optimized binary: `cargo build --release`
2. Verify correctness: `cargo test`
3. Measure performance: `cargo run --release`

## Benchmarks Report
- Update latency (avg, p50, p95, p99)
- Best bid / best ask
- Spread
- Random reads

## Correctness Coverage
- Basic bid/ask insertion and queries
- Updates, overwrites, removals

## Push Further
- Use a fixed-price grid (array indexing) if the price domain is bounded; eliminates hashing/heaps.
- Try faster hashers (e.g., ahash) or custom no-hash storage for tighter constants.
- Profile (`cargo flamegraph`, custom `cargo bench`) to find remaining cache/branch issues.
