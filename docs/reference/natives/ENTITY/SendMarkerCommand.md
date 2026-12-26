---
name: SendMarkerCommand
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SendMarkerCommand

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sends a command to a marker. True confirms the command type without guaranteeing that the marker changed.

```lua
SendMarkerCommand(markerNumber: integer, markerCommand: int64): boolean
```

## Parameters

- `markerNumber` (integer): Marker ID obtained when registering it.
- `markerCommand` (int64): Managed reference of one of four accepted types. The command uses the low byte of its first value.

## Returns

Sends a command to a marker. True confirms the command type without guaranteeing that the marker changed.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SendMarkerCommand(markerNumber, markerCommand)
```
