---
name: GetPerscharRequestBitIndex
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetPerscharRequestBitIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the request bit index for a persistent character. Zero can also mean a missing key.

```lua
GetPerscharRequestBitIndex(characterKey: Hash, entryKey: Hash): uint32
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `entryKey` (Hash): Nonzero character entry key.

## Returns

Reads the request bit index for a persistent character. Zero can also mean a missing key.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterKey: persistent character hash
-- entryKey: nonzero character entry key
print(GetPerscharRequestBitIndex(characterKey, entryKey))
```
