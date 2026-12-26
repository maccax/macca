---
name: GetVehicleNodeProperties
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetVehicleNodeProperties

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds a nearby road node and writes its density and property flags. Both outputs are cleared before the search.

```lua
GetVehicleNodeProperties(position: vector3): (boolean, integer, integer)
```

## Parameters

- `position` (vector3): World position.

## Returns

- `result` (boolean): What it says is not confirmed yet: true, most likely, when a node was found.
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
