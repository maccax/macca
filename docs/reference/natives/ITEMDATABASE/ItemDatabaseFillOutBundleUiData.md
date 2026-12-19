---
name: ItemDatabaseFillOutBundleUiData
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseFillOutBundleUiData

Fills the display record for a bundle.

```lua
ItemDatabaseFillOutBundleUiData(bundleHash: Hash, reserved: integer = 0): (boolean, bytes[24])
```

## Parameters

- `bundleHash` (Hash): Key of a bundle definition in the catalogue.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `completed` (boolean): Always true, even for an empty record.
- `outUiData` (bytes[24]): Display data or an empty record.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local completed, outUiData = ItemDatabaseFillOutBundleUiData(bundleHash)
print(completed, outUiData)
```

See also: ItemDatabaseFillOutUiData, ItemDatabaseFillOutBuyAwardUiData
