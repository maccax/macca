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
GetVehicleModCodes(itemKey: Hash, output: int64): int64
```

## Parameters

- `itemKey` (Hash): Key used to look up the item definition.
- `output` (int64): Initialized reference to the managed code list.

## Returns

- `output` (int64): output

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local output = GetVehicleModCodes(itemKey, 0)
print(output)
```

See also: ItemDatabaseFillOutItemInfo, ItemDatabaseIsKeyValid
