---
name: ResetPerscharEntry
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ResetPerscharEntry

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPerscharEntry(characterHash, 0)
```
