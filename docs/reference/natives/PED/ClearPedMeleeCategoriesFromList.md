---
name: ClearPedMeleeCategoriesFromList
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedMeleeCategoriesFromList

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the melee categories selected in a managed list.

```lua
ClearPedMeleeCategoriesFromList(ped: Ped, meleeCategories: int64): void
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
ClearPedMeleeCategoriesFromList(PlayerPedId(), meleeCategories)
```
