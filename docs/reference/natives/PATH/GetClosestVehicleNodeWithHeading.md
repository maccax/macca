---
name: GetClosestVehicleNodeWithHeading
kind: native
category: PATH
status: stable
confidence: verified
---

# GetClosestVehicleNodeWithHeading

Finds a nearby vehicle node and writes its position and heading on success.

```lua
GetClosestVehicleNodeWithHeading(position: vector3, nodeFlags: integer = 1): (boolean, vector3, number)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed.

## Returns

- `found` (boolean): True for a successful query. Consume the output fields only on success.
- `positionOut` (vector3): Resulting world position.
- `headingOut` (number): Heading at the selected point.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A heading goes from 0 to 360: 0 is north, 90 west.

## Example

```lua
local found, positionOut, headingOut = GetClosestVehicleNodeWithHeading(GetEntityCoords(PlayerPedId()))
print(found, positionOut, headingOut)
```
