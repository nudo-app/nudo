# 0058. The highlight cache keeps 256 blocks, least recently used out first

- Status: Accepted; amends [0056](0056-code-blocks-are-highlighted-by-the-language-of-their-fence.md)
- Date: 2026-11-27

## Context

[0056](0056-code-blocks-are-highlighted-by-the-language-of-their-fence.md) cached the tokens of each code block, keyed by language and whole code, 64 blocks, the oldest out first (#673). Two things were wrong with it. A hit did not refresh the entry, so a block drawn on every frame could be evicted while rarely used ones stayed. And every lookup built an owned `(String, String)` key, copying the whole block on every draw, hit or not.

Capacity matters as much as policy: a draw that walks more blocks than the cache holds, always in the same order, evicts exactly the block it needs next, under FIFO and under LRU alike, and the hit rate falls to zero.

## Decision

1. **The cache is least recently used out first.** Each entry carries a use stamp from a counter; a hit refreshes it, and a miss on a full cache drops the entry with the lowest stamp.
2. **It keeps 256 blocks**, up from 64, so a long task with many notes and comments fits in one draw. Memory stays bounded: entries hold categories and text, never styles.
3. **The lookup does not allocate.** The language and the code are hashed as `&str` with a hasher kept in the cache; entries are compared by hash first and then by the whole language and code, so a collision still cannot draw a block with the categories of another (the rule of 0056 stays). The `String`s of an entry are created only on a miss.
4. The scan is linear over at most 256 entries, cheaper per block than hashing into a map with owned keys, and needs no new crate.

Everything else in 0056 stands.

## Consequences

More than 256 blocks drawn in one frame still miss every time; avoiding the redraw itself is a separate matter.
