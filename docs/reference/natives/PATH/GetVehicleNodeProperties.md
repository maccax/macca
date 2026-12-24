---
name: GetVehicleNodeProperties
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetVehicleNodeProperties

Finds a nearby road node and writes its density and property flags. Both outputs are cleared before the search.

```lua
GetVehicleNodeProperties(position: vector3): (boolean, integer, integer)
```

## Parameters

- `position` (vector3): World position.

## Returns

- `result` (boolean): Finds a nearby road node and writes its density and property flags. Both outputs are cleared before the search.
- `densityOut` (integer): Density byte written as an integer.
- `flagsOut` (integer): Node property flags.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- the traffic of the nearest road
local found, density, flags = GetVehicleNodeProperties(GetEntityCoords(PlayerPedId()))
if found then print(density, flags) end
```
