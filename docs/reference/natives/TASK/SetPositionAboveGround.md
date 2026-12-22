---
name: SetPositionAboveGround
kind: native
category: TASK
status: stable
confidence: verified
---

# SetPositionAboveGround

Finds the ground below a position and gives the position 1.5 m above it: where to put a ped or a vehicle.

```lua
SetPositionAboveGround(groundCoords: vector3): (boolean, vector3)
```

## Parameters

- `groundCoords` (vector3): A position above the ground.

## Returns

- `result` (boolean): True when the ground was found.
- `groundCoords` (vector3): The same position, 1.5 m above the ground; unchanged when it was not found.

## Notes

Client only. Checked in game on 21/12/2026: the same height, 1.5 m above the ground, from 1, 15 or 60 m higher; at sea the sea floor counts as the ground.

## Example

```lua
local found, place = SetPositionAboveGround(vector3(-2036.0, -5684.0, 60.0))
if found then SetEntityCoords(PlayerPedId(), place) end
```
