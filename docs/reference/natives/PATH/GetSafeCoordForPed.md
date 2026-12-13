---
name: GetSafeCoordForPed
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetSafeCoordForPed

Searches for a suitable pedestrian position and writes it on success.

```lua
GetSafeCoordForPed(position: vector3, pavementFilter: boolean, positionOut: out vector3, nodeFlags: integer): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `pavementFilter` (boolean): Pedestrian placement filter. A pavement restriction is a candidate interpretation. Observed examples include false, true.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed. Observed examples include 0, 1.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
