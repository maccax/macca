---
name: GetClosestVehicleNodeWithHeading
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetClosestVehicleNodeWithHeading

Finds a nearby vehicle node and writes its position and heading on success.

```lua
GetClosestVehicleNodeWithHeading(position: vector3, positionOut: out vector3, headingOut: out number, nodeFlags: integer): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.
- `headingOut` (out number): Writable orientation associated with the selected road location. The angular unit is unconfirmed.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
