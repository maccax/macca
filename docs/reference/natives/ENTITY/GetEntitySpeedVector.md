---
name: GetEntitySpeedVector
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntitySpeedVector

Returns the velocity components in metres per second in the selected frame.

```lua
GetEntitySpeedVector(entity: Entity, relative: boolean): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `relative` (boolean): True expresses velocity along the entity's axes. False uses world axes. Seen in the game: 0.

## Returns

The velocity components in metres per second in the selected frame.

## Notes

Client only. Use relative velocity to distinguish forward and sideways motion. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntitySpeedVector(PlayerPedId(), true))
```
