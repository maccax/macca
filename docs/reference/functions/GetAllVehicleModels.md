---
name: GetAllVehicleModels
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# GetAllVehicleModels

Lists nonempty vehicle model names in catalogue order.

```lua
GetAllVehicleModels(): string[]
```

## Returns

Array of vehicle model names, indexed from 1.

## Notes

Client and server.

## Example

```lua
for _, name in ipairs(GetAllVehicleModels()) do print(name) end
```

See also: GetModelCatalog, IsModelAVehicle
