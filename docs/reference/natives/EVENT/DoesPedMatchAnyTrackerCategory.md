---
name: DoesPedMatchAnyTrackerCategory
kind: native
category: EVENT
status: stable
confidence: verified
---

# DoesPedMatchAnyTrackerCategory

Checks whether the target matches any selected tracking category for the ped. An empty mask returns false.

```lua
DoesPedMatchAnyTrackerCategory(ped: Ped, targetPed: Ped, trackerMask: int64, trackerOption: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `targetPed` (Ped): A different live target ped.
- `trackerMask` (int64): 64-bit mask. Only categories 0 through 50 are checked.
- `trackerOption` (boolean): Option passed to each category check. Try false first.

## Returns

Checks whether the target matches any selected tracking category for the ped. An empty mask returns false.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function tracks(ped, target, mask)
    return DoesPedMatchAnyTrackerCategory(ped, target, mask)
end
```
