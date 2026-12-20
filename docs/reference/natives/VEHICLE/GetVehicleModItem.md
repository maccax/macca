---
name: GetVehicleModItem
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleModItem

Gives the shop item of a part, which carries its name.

```lua
GetVehicleModItem(mod: uint32): integer
```

## Parameters

- `mod` (uint32): The key of the part.

## Returns

The key of the item, 0 when the part has none, -1 when the part does not exist.

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
local label = ItemDatabaseLocalizationGetValue(GetVehicleModItem(mod), 0x73186832, 0, 0)
print(GetLabelText(label))
```

See also: GetVehicleModsByCategory, ItemDatabaseLocalizationGetValue
