---
name: GetPerscharRequestGroupCode
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# GetPerscharRequestGroupCode

Reads the code apparently used to group a persistent character's requests before building a mask.

```lua
GetPerscharRequestGroupCode(characterKey: Hash, entryKey: uint32): uint32
```

## Parameters

- `characterKey` (Hash): Key used to look up the persistent character. 32-bit identifier for the lookup.
- `entryKey` (uint32): Lookup key of the entry. Unsigned integer input. Its valid application range is unresolved.

## Returns

Unsigned 32-bit result.

## Notes

Client only. The current result markers cannot retrieve this unsigned result. The example discards it. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharRequestGroupCode(characterKey, 0))
```
