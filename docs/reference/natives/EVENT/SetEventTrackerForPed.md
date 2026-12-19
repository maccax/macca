---
name: SetEventTrackerForPed
kind: native
category: EVENT
status: stable
confidence: strong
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

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEventTrackerForPed(PlayerPedId(), trackerProfile, 0)
```
