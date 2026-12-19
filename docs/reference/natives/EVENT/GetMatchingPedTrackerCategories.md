---
name: GetMatchingPedTrackerCategories
kind: native
category: EVENT
status: experimental
confidence: verified
---

# GetMatchingPedTrackerCategories

Checks which tracking categories match for two peds.

```lua
GetMatchingPedTrackerCategories(ped: Ped, target: Entity, mask: int64, testOption: boolean = false): (boolean, int64)
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `target` (Entity): Second ped in the test.
- `mask` (int64): Candidate categories in the low 51 bits.
- `testOption` (boolean): Option passed to each category test. Its gameplay meaning is unresolved.

## Returns

- `matched` (boolean): True if at least one category matched.
- `matchedMask` (int64): Matching bits from the mask, zero if none.
