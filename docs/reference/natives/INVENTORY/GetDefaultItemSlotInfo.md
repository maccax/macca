---
name: GetDefaultItemSlotInfo
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetDefaultItemSlotInfo

Finds the first slot the item fits and the parent provides.

```lua
GetDefaultItemSlotInfo(itemHash: Hash, parentItemHash: Hash, reserved: integer = 0): Hash
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `parentItemHash` (Hash): Catalogue key of the receiving parent item. Its category provides the candidate slots. Observed literals include 0xD74179C5.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

The matching slot key. A failed match returns the key for slotid_none (0xA1212100).

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDefaultItemSlotInfo(itemHash, parentItemHash))
```

See also: InventoryGetInventoryItemCompatibleSlots, ItemDatabaseGetHasSlotCount, GetItemSlotMaxCount
