---
name: IsPedTargettingEntity
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedTargettingEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the ped is targeting this entity.

```lua
IsPedTargettingEntity(ped: Ped, target: Entity, targetOption: boolean): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `target` (Entity): Live target entity.
- `targetOption` (boolean): Extra targeting check for a player-controlled ped.

## Returns

Checks whether the ped is targeting this entity.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsPedTargettingEntity(ped, target, targetOption)
```
