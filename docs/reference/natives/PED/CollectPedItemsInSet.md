---
name: CollectPedItemsInSet
kind: native
category: PED
status: stable
confidence: strong
---

# CollectPedItemsInSet

Collects items associated with the ped into a set, limited to 110 and the available space.

```lua
CollectPedItemsInSet(ped: Ped, itemSet: integer): void
```

## Parameters

- `ped` (Ped): Ped affected by the command.
- `itemSet` (integer): Existing set with capacity 256, at most 110 additions per call.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local set = CreateItemSet(true)
CollectPedItemsInSet(PlayerPedId(), set)
```
