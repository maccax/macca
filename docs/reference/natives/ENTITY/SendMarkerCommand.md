---
name: SendMarkerCommand
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SendMarkerCommand

Sends a command to a marker. True confirms the command type without guaranteeing that the marker changed.

```lua
SendMarkerCommand(markerNumber: integer, markerCommand: int64): boolean
```

## Parameters

- `markerNumber` (integer): Marker ID obtained when registering it.
- `markerCommand` (int64): Managed reference of one of four accepted types. The command uses the low byte of its first value.

## Returns

True if the command type was recognized, even if the marker remained unchanged.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SendMarkerCommand(0, 0))
```
