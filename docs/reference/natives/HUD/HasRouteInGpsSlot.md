---
name: HasRouteInGpsSlot
kind: native
category: HUD
status: stable
confidence: strong
---

# HasRouteInGpsSlot

Checks whether the selected GPS slot contains a route.

```lua
HasRouteInGpsSlot(slot: integer): boolean
```

## Parameters

- `slot` (integer): GPS route slot, from 0 to 3. The game uses 1 to 3.

## Returns

true if the selected GPS slot contains a route, otherwise false.

## Notes

Client only. 0 to 3. Beyond that, nothing happens.

## Example

```lua
for slot = 1, 3 do
    if HasRouteInGpsSlot(slot) then print(slot) end
end
```

See also: GetPedWaypointProgress, GetVehicleWaypointProgress
