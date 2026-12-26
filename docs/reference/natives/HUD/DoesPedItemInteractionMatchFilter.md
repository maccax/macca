---
name: DoesPedItemInteractionMatchFilter
kind: native
category: HUD
status: experimental
confidence: strong
---

# DoesPedItemInteractionMatchFilter

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests the ped's item interaction against two ranges and a set of conditions.

```lua
DoesPedItemInteractionMatchFilter(ped: Ped, filter: bytes[24]): boolean
```

## Parameters

- `ped` (Ped): A ped in the world.
- `filter` (bytes[24]): Four floats in min and max pairs followed by a 32-bit mask. Nonpositive bounds are ignored.

## Returns

Tests the ped's item interaction against two ranges and a set of conditions.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
DoesPedItemInteractionMatchFilter(ped, filter)
```
