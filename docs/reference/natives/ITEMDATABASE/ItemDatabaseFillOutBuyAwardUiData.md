---
name: ItemDatabaseFillOutBuyAwardUiData
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseFillOutBuyAwardUiData

Reads the display data of a buyable award.

```lua
ItemDatabaseFillOutBuyAwardUiData(awardHash: Hash, reserved: integer = 0): (boolean, bytes[24])
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outUiData` (bytes[24]): Display data or an empty record.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outUiData = ItemDatabaseFillOutBuyAwardUiData(awardHash)
print(success, outUiData)
```

See also: ItemDatabaseFillOutBundleUiData, ItemDatabaseFillOutUiData
