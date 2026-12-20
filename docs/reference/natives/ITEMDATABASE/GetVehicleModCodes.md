---
name: GetVehicleModCodes
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# GetVehicleModCodes

Collects codes associated with a vehicle modification key.

```lua
GetVehicleModCodes(itemKey: Hash): table
```

## Parameters

- `itemKey` (Hash): Key used to look up the item definition.

## Returns

- `output` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
for _, code in ipairs(GetVehicleModCodes(modHash)) do print(code) end
```

See also: ItemDatabaseFillOutItemInfo, ItemDatabaseIsKeyValid
