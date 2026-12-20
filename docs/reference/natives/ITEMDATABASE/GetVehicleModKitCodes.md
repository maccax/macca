---
name: GetVehicleModKitCodes
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# GetVehicleModKitCodes

Lists the codes attached to a mod kit. What each code means is still unknown: these are not the modifications of the kit.

```lua
GetVehicleModKitCodes(itemKey: Hash): table
```

## Parameters

- `itemKey` (Hash): The mod kit, from GetVehicleModKit.

## Returns

- `output` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Seen in game on 20/12/2026: one code, 10, for the kit of the akane.

## Example

```lua
local kit = GetVehicleModKit(GetVehiclePedIsUsing(PlayerPedId()))
for _, code in ipairs(GetVehicleModKitCodes(kit)) do print(code) end
```

See also: GetVehicleModKit, SetVehicleMod, GetVehicleModCodes
