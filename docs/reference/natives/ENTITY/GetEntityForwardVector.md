---
name: GetEntityForwardVector
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityForwardVector

Returns the entity's forward axis in world coordinates.

```lua
GetEntityForwardVector(entity: Entity): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The entity's forward axis in world coordinates.

## Notes

Client only. The forward direction follows the local Y axis. An entity that does not exist yields a zero vector. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityForwardVector(PlayerPedId()))
```

See also: GetEntityForwardVectorYx, GetEntityBoneIndexByName, IsEntityTouchingEntity
