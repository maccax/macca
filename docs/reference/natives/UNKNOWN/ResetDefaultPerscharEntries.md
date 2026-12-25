---
name: ResetDefaultPerscharEntries
kind: native
category: UNKNOWN
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
ResetDefaultPerscharEntries(characterHash)
```
