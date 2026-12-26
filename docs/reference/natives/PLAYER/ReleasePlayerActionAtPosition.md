---
name: ReleasePlayerActionAtPosition
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ReleasePlayerActionAtPosition

Releases one reference to a player action at a point. Releasing the last reference removes the entry.

```lua
ReleasePlayerActionAtPosition(actionCode: Hash, actionPoint: vector3): void
```

## Parameters

- `actionCode` (Hash): Key of the action associated with the target.
- `actionPoint` (vector3): Nonzero world point. Matching allows 0.01 along each axis.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleasePlayerActionAtPosition(actionCode, GetEntityCoords(PlayerPedId()))
```
