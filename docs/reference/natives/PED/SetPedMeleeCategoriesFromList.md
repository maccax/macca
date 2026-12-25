---
name: SetPedMeleeCategoriesFromList
kind: native
category: PED
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- meleeCategories: managed list reference with melee indices from 0 to 63
SetPedMeleeCategoriesFromList(PlayerPedId(), meleeCategories)
```
