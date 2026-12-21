---
name: BacktraceLogValueVector
kind: native
category: CAM
status: stable
confidence: verified
---

# BacktraceLogValueVector

Appends three coordinates to the diagnostic log.

```lua
BacktraceLogValueVector(value: vector3): void
```

## Parameters

- `value` (vector3): Vector to log.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BacktraceLogValueVector(GetEntityCoords(PlayerPedId()))
```
