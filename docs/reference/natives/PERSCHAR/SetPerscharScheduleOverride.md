---
name: SetPerscharScheduleOverride
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# SetPerscharScheduleOverride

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharScheduleOverride(characterHash, overrideKey)
```
