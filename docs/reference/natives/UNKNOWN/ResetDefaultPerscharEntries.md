---
name: ResetDefaultPerscharEntries
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# ResetDefaultPerscharEntries

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
