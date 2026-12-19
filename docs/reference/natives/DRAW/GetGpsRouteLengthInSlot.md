---
name: GetGpsRouteLengthInSlot
kind: native
category: DRAW
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetGpsRouteLengthInSlot(0))
```

See also: GetScreenCoordFromWorldCoord
