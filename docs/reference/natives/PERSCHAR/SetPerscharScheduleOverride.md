---
name: SetPerscharScheduleOverride
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# SetPerscharScheduleOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes the override key linked to the persistent character's schedule. Zero clears the link.

```lua
SetPerscharScheduleOverride(characterHash: Hash, overrideKey: Hash): void
```

## Parameters

- `characterHash` (Hash): Persistent character key.
- `overrideKey` (Hash): Observed override key or zero to remove the link.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
-- overrideKey: observed override key or zero to remove the link
SetPerscharScheduleOverride(characterHash, overrideKey)
```
