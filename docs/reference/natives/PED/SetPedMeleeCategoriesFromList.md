---
name: SetPedMeleeCategoriesFromList
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMeleeCategoriesFromList

Enables the selected melee categories without clearing existing ones.

```lua
SetPedMeleeCategoriesFromList(ped: Ped, meleeCategories: int64): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `meleeCategories` (int64): Managed list reference with melee indices from 0 to 63.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedMeleeCategoriesFromList(PlayerPedId(), 0)
```
