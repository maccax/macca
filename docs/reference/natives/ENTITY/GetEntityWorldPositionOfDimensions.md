---
name: GetEntityWorldPositionOfDimensions
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# GetEntityWorldPositionOfDimensions

Writes two world positions describing the bounds of the entity.

```lua
GetEntityWorldPositionOfDimensions(entity: Entity, minOut: out<vector3>, maxOut: out<vector3>): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `minOut` (out<vector3>): Writable 16-byte vector for the corresponding bound in world coordinates, in metres.
- `maxOut` (out<vector3>): Writable 16-byte vector for the corresponding bound in world coordinates, in metres.

## Returns

No return value.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- GetEntityWorldPositionOfDimensions requires writable native storage.
```

See also: GetEntityForwardVector, GetWorldPositionOfEntityBone
