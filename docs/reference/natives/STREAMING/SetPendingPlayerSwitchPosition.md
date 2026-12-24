---
name: SetPendingPlayerSwitchPosition
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# SetPendingPlayerSwitchPosition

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
