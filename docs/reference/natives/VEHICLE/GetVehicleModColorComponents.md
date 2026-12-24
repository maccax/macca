---
name: GetVehicleModColorComponents
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleModColorComponents

Gives the colour of a paint.

```lua
GetVehicleModColorComponents(modHash: Hash): (boolean, uint32, uint32, uint32)
```

## Parameters

- `modHash` (Hash): The key of a paint.

## Returns

- `result` (boolean): true when the part is a paint
- `redOut` (uint32): Red, from 0 to 255
- `greenOut` (uint32): Green
- `blueOut` (uint32): Blue

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
-- the paints of the car
for _, mod in ipairs(GetVehicleInstalledMods(GetVehiclePedIsUsing(PlayerPedId()))) do
    local found, red, green, blue = GetVehicleModColorComponents(mod)
    if found then print(red, green, blue) end
end
```

See also: GetVehicleModsByCategory, SetVehicleMod
