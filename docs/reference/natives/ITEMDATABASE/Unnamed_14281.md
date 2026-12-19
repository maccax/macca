---
name: Unnamed_14281
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# Unnamed_14281

Searches item data using several selectors. A zero fourth selector omits one key comparison.

```lua
Unnamed_14281(entryKey: integer, firstList: integer, secondList: integer, optionalKey: integer, reserved: integer): boolean
```

## Parameters

- `entryKey` (integer): Key matched against pairs in the lists.
- `firstList` (integer): Code selecting the first list.
- `secondList` (integer): Code selecting the second list.
- `optionalKey` (integer): Additional key, zero skips this comparison.
- `reserved` (integer): Word passed by the adapter with no visible use by the target.

## Returns

Boolean.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14281` is a placeholder. An idea? Open an issue.
