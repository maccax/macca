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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local completed, outUiData = ItemDatabaseFillOutUiData(itemHash)
print(completed, outUiData)
```

See also: ItemDatabaseFillOutBundleUiData, ItemDatabaseFillOutBuyAwardUiData
