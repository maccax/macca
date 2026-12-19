---
name: GetVehicleModCategory
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleModCategory

Returns the category of a part, the one GetVehicleMod takes.

```lua
GetVehicleModCategory(mod: Hash): Hash
```

## Parameters

- `mod` (Hash): Key of the part.

## Returns

Category of the part, -1 when the key is unknown.

## Notes

Client only. Read from the code of the game; not checked apart in game yet.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
local part = 0xF39F2510 -- a livery of the Sultan
print(GetVehicleMod(car, GetVehicleModCategory(part)) == part)
```

See also: GetVehicleMod, SetVehicleMod
