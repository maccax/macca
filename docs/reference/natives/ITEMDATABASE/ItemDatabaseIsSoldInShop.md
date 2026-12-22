---
name: ItemDatabaseIsSoldInShop
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseIsSoldInShop

Tells whether a shop of the game sells an item, for one character and one kind of display.

```lua
ItemDatabaseIsSoldInShop(itemHash: Hash, sellingMode: Hash, shopList: Hash, displayType: Hash = 0, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): The item, as everywhere in the catalogue.
- `sellingMode` (Hash): How the shop sells. 0x154B9850 is the one of the game; 0, 0xC30AD964, 0x926C187C and 0x3A7DC748 gave the same answers. 0x15812A9B adds the two bulletproof vests to every shop.
- `shopList` (Hash): The list of the shop. A shop has one per character: 0xCF8E24BD is the one of a main character at NOLA.
- `displayType` (Hash): The kind of display, 0 for any. It is also the key of the name the game shows: 0x7E91CB52 for watches, 0x4131C710 for trousers.
- `reserved` (integer): 0.

## Returns

True if the shop sells the item on this kind of display.

## Notes

Client only. Checked in game on 22/12/2026, on 247 shop lists. About 90,000 calls a second: spread a search through the whole catalogue over several frames.

## Example

```lua
-- The classic analogue watch, in the list of a main character at NOLA.
local WATCH, MODE, NOLA_LIST = 0x55C9D860, 0x154B9850, 0xCF8E24BD
print(ItemDatabaseIsSoldInShop(WATCH, MODE, NOLA_LIST, 0x7E91CB52)) -- true: on the display of watches
print(ItemDatabaseIsSoldInShop(WATCH, MODE, NOLA_LIST, 0x4131C710)) -- false: not with the trousers
```

See also: ItemDatabaseCreateItemCollection, ItemDatabaseGetAcquireCost, ItemDatabaseIsKeyValid
