---
name: MakeObjectNotCarriable
kind: native
category: TASK
status: stable
confidence: strong
---

# MakeObjectNotCarriable

Marks an object as unavailable for carrying.

```lua
MakeObjectNotCarriable(entity: Entity): void
```

## Parameters

- `entity` (Entity): World entity affected by the operation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
MakeObjectNotCarriable(PlayerPedId())
```
