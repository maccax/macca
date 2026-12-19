---
name: ItemDatabaseGetAcquireCostsCount
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseGetAcquireCostsCount

Counts the acquisition-cost entries for an item key.

```lua
ItemDatabaseGetAcquireCostsCount(itemHash: Hash, reserved: integer = 0): uint32
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash. Observed literals include 0xC791951B, 0x7CE0F1C9, 0xEC791F72.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Number of acquisition-cost entries, from 0 through 65535. Zero also covers a missing definition.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseGetAcquireCostsCount(itemHash))
```

See also: ItemDatabaseGetAcquireCost, ItemDatabaseGetBundleAcquireCost
