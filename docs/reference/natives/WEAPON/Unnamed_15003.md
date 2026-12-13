---
name: Unnamed_15003
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# Unnamed_15003

Reads a weapon-item property in the character's inventory, optionally selecting an item by a four-word GUID.

```lua
Unnamed_15003(ped: Ped, itemGuid: input buffer): integer
```

## Parameters

- `ped` (Ped): Live character reference.
- `itemGuid` (input buffer): Reference to the item identifier used by the inventory lookup.

## Returns

A weapon-item property in the character's inventory, optionally selecting an item by a four-word GUID.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15003` is a placeholder. An idea? Open an issue.
