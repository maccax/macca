---
name: ReleasePlayerActionAtPosition
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ReleasePlayerActionAtPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
ReleasePlayerActionAtPosition(actionCode, actionPoint)
```
