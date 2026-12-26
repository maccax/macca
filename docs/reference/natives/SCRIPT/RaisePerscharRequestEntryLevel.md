---
name: RaisePerscharRequestEntryLevel
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# RaisePerscharRequestEntryLevel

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RaisePerscharRequestEntryLevel(characterHash, 0)
```
