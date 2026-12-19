---
name: GetCgOffset
kind: native
category: PHYSICS
status: stable
confidence: strong
---

# GetCgOffset

Returns the centre-of-gravity offset from the entity's physics data.

```lua
GetCgOffset(entity: Entity): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The centre-of-gravity offset from the entity's physics data.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCgOffset(PlayerPedId()))
```
