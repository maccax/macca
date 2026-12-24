---
name: ItemDatabaseFillOutUiData
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseFillOutUiData

Fills the item display record, using empty display data when the lookup fails.

```lua
ItemDatabaseFillOutUiData(itemHash: Hash, reserved: integer = 0): (boolean, bytes[24])
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash. Observed literals include 0xC3A087DC.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `completed` (boolean): Always true, even for an empty record.
- `outUiData` (bytes[24]): Display data or an empty record.

## Notes

Client only. Seen in game on 23/12/2026: the first four bytes are the label of the name, for GetLabelText. The other texts: ItemDatabaseLocalizationGetValue.

## Example

```lua
-- the name of a weapon, in the language of the player
local _, data = ItemDatabaseFillOutUiData('weaponspec_pistol_service_default')
print(GetLabelText((string.unpack('<I4', data))))
```

See also: ItemDatabaseFillOutBundleUiData, ItemDatabaseFillOutBuyAwardUiData
