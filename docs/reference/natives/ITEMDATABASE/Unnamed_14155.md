---
name: Unnamed_14155
kind: native
category: ITEMDATABASE
status: experimental
confidence: guess
---

# Unnamed_14155

Returns a 16-byte view of an item list consisting of a data reference, an element count and a 24-byte stride. Variant zero selects the default list.

```lua
Unnamed_14155(itemKey: integer, variant: integer, reserved: integer): bytes[16]
```

## Parameters

- `itemKey` (integer): Key of the item definition.
- `variant` (integer): Variant selector. The description lists known special cases.
- `reserved` (integer): Pass 0 as in all observed calls. The adapter loads this value and the lookup does not use it. Observed values (0).

## Returns

A 16-byte result. The current binding has no established result marker for this layout. Returns a 16-byte view of an item list consisting of a data reference, an element count and a 24-byte stride.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14155` is a placeholder. An idea? Open an issue.
