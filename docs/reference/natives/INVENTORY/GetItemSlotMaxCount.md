---
name: GetItemSlotMaxCount
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetItemSlotMaxCount

Reads the maximum item count configured for a slot, falling back to the default entry.

```lua
GetItemSlotMaxCount(itemHash: Hash, slotHash: Hash, reserved: integer = 0): integer
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `slotHash` (Hash): Slot definition key. It identifies a named position on an inventory item or its category. Observed literals include 0xE2F17C38.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Capacity in item units. Zero is returned when no item definition or applicable capacity exists.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetItemSlotMaxCount(itemHash, slotHash))
```

See also: ItemDatabaseGetHasSlotCount, InventoryGetInventoryItemCompatibleSlots, InventoryGetInventoryItemFitSlot
