---
name: Unnamed_15003
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# Unnamed_15003

Reads a weapon-item property in the character's inventory, optionally selecting an item by a four-word GUID.

```lua
Unnamed_15003(ped: Ped, itemGuid: bytes[16]): integer
```

## Parameters

- `ped` (Ped): Live character reference.
- `itemGuid` (bytes[16]): Optional weapon GUID made of four 32-bit words.

## Returns

A weapon-item property in the character's inventory, optionally selecting an item by a four-word GUID.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15003` is a placeholder. An idea? Open an issue.
