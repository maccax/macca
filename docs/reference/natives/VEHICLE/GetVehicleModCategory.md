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

- `mod` (Hash): The part: its name, for example rim_street_003, or its key, as GetVehicleMod returns it.

## Returns

Category of the part, -1 when the key is unknown.

## Notes

Client only. Read from the code of the game; not checked apart in game yet.

## Example

```lua
print(GetVehicleModCategory('rim_street_003') == GetHashKey('rims'))
```

See also: GetVehicleMod, SetVehicleMod
