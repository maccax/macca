---
name: Unnamed_14321
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# Unnamed_14321

Collects entries from an item definition, optionally applying a selector. Returns a managed collection or zero.

```lua
Unnamed_14321(itemCode: uint32, selector: internal reference, option: integer): managed object
```

## Parameters

- `itemCode` (uint32): Code selecting an item definition.
- `selector` (internal reference): Code selecting an entry, mode or field.
- `option` (integer): Switch that selects a processing path. What it means in the game is not known yet. Seen in the game: 0.

## Returns

Managed reference supplied to the calling script.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14321` is a placeholder. An idea? Open an issue.
