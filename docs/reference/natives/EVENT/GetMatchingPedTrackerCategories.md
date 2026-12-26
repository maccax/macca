---
name: GetMatchingPedTrackerCategories
kind: native
category: EVENT
status: stable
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
- `testOption` (boolean): Option passed to each category test. What it means in the game is not known yet.

## Returns

- `matched` (boolean): True if at least one category matched.
- `matchedMask` (int64): Matching bits from the mask, zero if none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function categories(ped, target, mask)
    local matched, matchedMask = GetMatchingPedTrackerCategories(ped, target, mask)
    return matched and matchedMask or 0
end
```
