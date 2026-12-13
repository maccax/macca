---
name: SetEventTrackerForPed
kind: native
category: EVENT
status: experimental
confidence: probable
---

# SetEventTrackerForPed

Selects a registered tracking profile for a ped.

```lua
SetEventTrackerForPed(ped: Ped, trackerProfile: Hash, trackerSlot: integer): void
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `trackerProfile` (Hash): Configuration identifier looked up in the tracker profile list.
- `trackerSlot` (integer): Tracker slot on the ped. The four slots are numbered 0 through 3.

## Returns

No return value.
