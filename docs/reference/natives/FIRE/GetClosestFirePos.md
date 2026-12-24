---
name: GetClosestFirePos
kind: native
category: FIRE
status: stable
confidence: verified
---

# GetClosestFirePos

Finds the position of the closest active fire to the supplied point.

```lua
GetClosestFirePos(firePosition: vector3, position: vector3): (boolean, vector3)
```

## Parameters

- `firePosition` (vector3): Initial vector. Set it to zero.
- `position` (vector3): World coordinates in metres, in x, y, z order.

## Returns

- `found` (boolean): True when the nearest position was written. On failure the destination is left untouched.
- `firePosition` (vector3): Position of the nearest fire.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- how far is the nearest fire?
local at = GetEntityCoords(PlayerPedId())
local found, fire = GetClosestFirePos(vector3(0.0, 0.0, 0.0), at)
if found then print(#(fire - at), 'metres') end
```

See also: StartScriptFire, StopFireInRange, GetNumberOfFiresInRange
