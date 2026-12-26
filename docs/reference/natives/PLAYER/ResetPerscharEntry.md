---
name: ResetPerscharEntry
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# ResetPerscharEntry

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resets one persistent character entry and attempts to remove its effects from the active ped.

```lua
ResetPerscharEntry(characterHash: Hash, perscharEntry: integer): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.
- `perscharEntry` (integer): Key of an existing persistent character entry.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetPerscharEntry(characterHash, perscharEntry)
```
