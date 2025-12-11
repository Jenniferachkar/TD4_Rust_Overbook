# 1. High-Performance Order Book in Rust
In-memory order book focused on fast best bid/ask reads and batched micro-benchmarks.

## 2. Objective of the Project
Keep top-of-book queries near constant time while supporting frequent price-level updates, and surface perf numbers to guide optimizations.

## 3. What Is an Order Book?
It stores bids (buy) and asks (sell) at specific prices with quantities. Bids are ordered from highest to lowest; asks from lowest to highest. Best bid/ask define the top of book and the spread between them.

## 4. Project Structure
TD4_Rust_Overbook/
|
|- src/
|  |- main.rs        # console entrypoint + scenario + tests
|  |- interfaces.rs  # OrderBook trait, types, Side/Update enums
|  |- orderbook.rs   # HashMap + BinaryHeap implementation
|  |- benchmarks.rs  # batched micro-benchmark harness

## 5. OrderBook Trait - Required Methods
- `fn new() -> Self`
- `fn apply_update(&mut self, update: Update)`
- `fn get_spread(&self) -> Option<Price>`
- `fn get_best_bid(&self) -> Option<Price>`
- `fn get_best_ask(&self) -> Option<Price>`
- `fn get_quantity_at(&self, price: Price, side: Side) -> Option<Quantity>`
- `fn get_top_levels(&self, side: Side, n: usize) -> Vec<(Price, Quantity)>`
- `fn get_total_quantity(&self, side: Side) -> Quantity`

## 6. Core Operations (Hot Path)
- `apply_update` dispatches to `set_bid`/`set_ask` or removals.
- `set_bid`/`set_ask` write into side-specific `HashMap`s and push prices into heaps only when a level is new.
- Best bid/ask are updated eagerly on inserts; removals lazily refresh via heap pop-and-skip of stale prices.

## 7. Query Operations
- `get_best_bid` / `get_best_ask` return cached best prices.
- `get_spread` computes ask minus bid when both exist.
- `get_quantity_at` reads a level's size.
- `get_top_levels` returns the first N prices sorted per side.
- `get_total_quantity` sums all quantities on a side.

## 8. How to Run
`cargo run --release`

## 9. How to Run Tests
`cargo test`

## 10. How to Run Benchmarks
`cargo run --release` (runs the built-in micro-benchmark harness). If you add a Criterion/benches setup, you can also use `cargo bench`.

## 11. Benchmark Metrics
- Average/P50/P95/P99 update latency (ns per op)
- Average best bid, best ask, and spread query latency
- Average random read latency
- Total operations executed

## 12. Example Output
```
Running Naive OrderBook Benchmark...

============================================================
  BENCHMARK RESULTS: OrderBook
============================================================
  Total Operations: 100000
  ---
  Update Operations:
    Average: 18.42 ns
    P50:     17 ns
    P95:     22 ns
    P99:     28 ns
  ---
  Get Best Bid:
    Average: 2.10 ns
  ---
  Get Best Ask:
    Average: 2.05 ns
  ---
  Get Spread:
    Average: 2.15 ns
  ---
  Random Reads:
    Average: 4.30 ns
============================================================

 Competition Goal: Achieve sub-nanosecond operations!
 Tips:
   - Use cache-friendly data structures
   - Consider BTreeMap for sorted access
   - Pre-allocate where possible
   - Profile with 'cargo flamegraph'
   - Use 'cargo bench' for micro-benchmarks
```

## 13. Optimization Techniques
- O(1) best bid/ask lookups via cached tops and lazy heap cleanup.
- Single write per update; no duplicate heap pushes on rewrites.
- Pre-allocation of maps/heaps to avoid rehashing during bursts.
- Batched timing to hide stopwatch overhead and expose inner-loop cost.

## 14. Data Structure Choices
- `HashMap<Price, Quantity>` per side for fast level updates.
- `BinaryHeap<Price>` for bids and `BinaryHeap<Reverse<Price>>` for asks to discover best prices.
- Cached `best_bid` / `best_ask` fields to avoid heap peeks on every query.

## 15. Correctness Tests Overview
- `test_basic_operations` checks best bid/ask, spread, and quantities after inserts.
- `test_updates_and_removes` verifies overwrites, zero-quantity deletes, and explicit removes.
- Both live in `src/main.rs` under `#[cfg(test)]`.

## 16. Advanced Performance Tips
- Switch to a custom fast hasher (e.g., ahash) to cut hashing cost.
- Use fixed-price grids (array indexing) if price domain is bounded.
- Align hot structs, reduce branching, and keep hot data contiguous.
- Profile with `cargo flamegraph` and compare `cargo run --release` vs `cargo bench`.

## 17. Competition Goal
Drive update and query latency toward sub-nanosecond in the hot path.

## 18. Conclusion
This project provides a minimal, measurable order book core with clear extension points for faster data structures, better hashers, and more advanced matching logic if you need it.
