---
name: SetPerscharStateEntryWeight
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# SetPerscharStateEntryWeight

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the weight of an existing persistent character state entry. Values outside the allowed range are ignored.

```lua
SetPerscharStateEntryWeight(characterKey: Hash, entryKey: Hash, weight: number): void
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `entryKey` (Hash): Nonzero character entry key.
- `weight` (number): Weight from 0 through 1.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterKey: persistent character hash
-- entryKey: nonzero character entry key
SetPerscharStateEntryWeight(characterKey, entryKey, 1.0)
```
