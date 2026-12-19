---
name: GetEntityForwardVectorYx
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityForwardVectorYx

Returns the normalized local X axis expressed in world coordinates.

```lua
GetEntityForwardVectorYx(entity: Entity): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The normalized local X axis expressed in world coordinates.

## Notes

Client only. This is the local X direction, perpendicular to the usual forward direction on an orthonormal transform. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityForwardVectorYx(PlayerPedId()))
```

See also: GetEntityForwardVector
