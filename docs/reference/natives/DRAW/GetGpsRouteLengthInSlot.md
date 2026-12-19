---
name: GetGpsRouteLengthInSlot
kind: native
category: DRAW
status: experimental
confidence: verified
---

# GetGpsRouteLengthInSlot

Returns the length of the route in the selected GPS slot, including its fractional part.

```lua
GetGpsRouteLengthInSlot(slot: integer): number
```

## Parameters

- `slot` (integer): GPS route slot to check, zero or one in observed calls.

## Returns

Single-precision number. Reads a floating-point value from the view selected by index.

## Notes

Experimental client call.

See also: GetScreenCoordFromWorldCoord
