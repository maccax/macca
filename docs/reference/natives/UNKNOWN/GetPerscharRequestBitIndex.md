---
name: GetPerscharRequestBitIndex
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetPerscharRequestBitIndex

Reads the request bit index for a persistent character. Zero can also mean a missing key.

```lua
GetPerscharRequestBitIndex(characterKey: Hash, entryKey: Hash): uint32
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `entryKey` (Hash): Nonzero character entry key.

## Returns

The persistent character's request bit index, with 0 also possible for a missing key.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharRequestBitIndex(characterKey, entryKey))
```
