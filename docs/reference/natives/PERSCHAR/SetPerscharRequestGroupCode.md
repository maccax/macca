---
name: SetPerscharRequestGroupCode
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# SetPerscharRequestGroupCode

Updates the code used to group a persistent character's requests. Both keys must identify an existing entry.

```lua
SetPerscharRequestGroupCode(characterKey: Hash, entryKey: uint32, groupCode: uint32): void
```

## Parameters

- `characterKey` (Hash): Key used to look up the persistent character. 32-bit identifier for the lookup.
- `entryKey` (uint32): Lookup key of the entry. Unsigned integer input. Its valid application range is unresolved.
- `groupCode` (uint32): Likely request grouping code.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharRequestGroupCode(characterKey, 0, 0)
```
