---
name: ItemDatabaseLocalizationGetValue
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseLocalizationGetValue

Gives one text of an item of the game: its name, its maker, its description.

```lua
ItemDatabaseLocalizationGetValue(itemHash: Hash, labelType: Hash, valueIndex: integer, reserved: integer = 0): Hash
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `labelType` (Hash): Label type key returned for the item by ItemDatabaseLocalizationGetType. It selects the list to read.
- `valueIndex` (integer): Zero-based index below the value count for this item and label type. Observed literals include 0.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

The label of the text, for GetLabelText; 0 when the item has no text of this kind.

## Notes

Client only. Seen in game on 23/12/2026 on the 109 weapons. The kinds of text of a weapon: 0x73186832 the name, 0x00DCA6E6 the full name ("KZ-59 Assault Rifle"), 0x52024954 the class, 0x6226C767 the exact kind, 0x5AE7CC58 the maker, 0x15E1EF00 the calibre, 0xB1359FD7 how it fires, 0x6BB4C3BC the description. All have a name; about half have the others.

## Example

```lua
local weapon = GetHashKey('weaponspec_autorifle_assault_default')
local name = ItemDatabaseLocalizationGetValue(weapon, 0x00DCA6E6, 0)
local maker = ItemDatabaseLocalizationGetValue(weapon, 0x5AE7CC58, 0)
print(GetLabelText(name), GetLabelText(maker)) -- in the language of the player
```

See also: GetLabelText, ItemDatabaseLocalizationGetType, ItemDatabaseLocalizationGetNumLabelTypes, ItemDatabaseLocalizationGetNumValues
