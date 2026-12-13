---
name: Unnamed_13577
kind: native
category: WEAPON
status: experimental
confidence: guess
---

# Unnamed_13577

Resolves the ped's weapon or ammunition entry and caps the quantity using the available amounts and a fixed upper bound of 25000. Returns false if lookup fails.

```lua
Unnamed_13577(ped: Ped, itemId: input pointer): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped. An observed input source supplies a ped.
- `itemId` (input pointer): Caller-owned input storage in position 2. Its exact role is unresolved.

## Returns

Boolean. Returns false if lookup fails.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_13577` is a placeholder. An idea? Open an issue.
