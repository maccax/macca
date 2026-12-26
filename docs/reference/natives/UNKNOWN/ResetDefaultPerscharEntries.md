---
name: ResetDefaultPerscharEntries
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# ResetDefaultPerscharEntries

Resets the default entries of a persistent character and refreshes their effects.

```lua
ResetDefaultPerscharEntries(characterHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Persistent character key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetDefaultPerscharEntries(characterHash)
```
