---
name: GetMatchingPedTrackerCategories
kind: native
category: EVENT
status: experimental
confidence: strong
---

# GetMatchingPedTrackerCategories

Tests the requested tracker categories against an entity and writes the matching bits.

```lua
GetMatchingPedTrackerCategories(ped: Ped, target: Entity, mask: int64, matchedMask: output uint64, testOption: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `target` (Entity): Other entity whose tracked relation is tested.
- `mask` (int64): Candidate categories in the low 51 bits.
- `matchedMask` (output uint64): Receives the subset of matching bits.
- `testOption` (boolean): Option passed to each category test. Its gameplay meaning is unresolved.

## Returns

True if at least one category matched.
