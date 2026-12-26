---
name: SetPendingPlayerSwitchPosition
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# SetPendingPlayerSwitchPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Prepares a position for a future transition when the slot is free.

```lua
SetPendingPlayerSwitchPosition(position: vector3): void
```

## Parameters

- `position` (vector3): World point to check.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPendingPlayerSwitchPosition(GetEntityCoords(PlayerPedId()))
```
