---
name: SetForceObjectThisFrame
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetForceObjectThisFrame

Submits a position and strength for the object system for the current frame.

```lua
SetForceObjectThisFrame(position: vector3, influence: number): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `influence` (number): Scalar combined with the frame's world position. Unit is not confirmed yet.

## Returns

No return value.

## Notes

Client only. The scalar is capped at 30. Values below 1 select 1. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetForceObjectThisFrame(GetEntityCoords(PlayerPedId()), 1.0)
```
