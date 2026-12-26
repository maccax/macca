---
name: RaisePerscharRequestEntryLevel
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# RaisePerscharRequestEntryLevel

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Raises a persistent character request entry to a higher level only.

```lua
RaisePerscharRequestEntryLevel(characterHash: Hash, requestedLevel: integer): void
```

## Parameters

- `characterHash` (Hash): Persistent character key.
- `requestedLevel` (integer): Higher level to look up in the mapping table.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
-- requestedLevel: higher level to look up in the mapping table
RaisePerscharRequestEntryLevel(characterHash, requestedLevel)
```
