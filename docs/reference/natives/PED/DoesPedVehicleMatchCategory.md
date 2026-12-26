---
name: DoesPedVehicleMatchCategory
kind: native
category: PED
status: stable
confidence: strong
---

# DoesPedVehicleMatchCategory

Tests the ped's associated vehicle against a category. Some checks also depend on the ped.

```lua
DoesPedVehicleMatchCategory(ped: Ped, transportTest: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `transportTest` (integer): Criterion from 0 through 8. Value 6 restricts the check to type 1.

## Returns

True if the ped's associated vehicle matches the category, accounting for any conditions on the ped.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(DoesPedVehicleMatchCategory(PlayerPedId(), 0))
```
