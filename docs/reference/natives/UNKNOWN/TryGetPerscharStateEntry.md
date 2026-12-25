---
name: TryGetPerscharStateEntry
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# TryGetPerscharStateEntry

Copies a persistent character state entry if found. The record includes a time value and a weight.

```lua
TryGetPerscharStateEntry(characterKey: Hash, entryKey: Hash): (boolean, bytes[16])
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `entryKey` (Hash): Nonzero character entry key.

## Returns

- `result` (boolean): Copies a persistent character state entry if found. The record includes a time value and a weight.
- `record` (bytes[16]): Sixteen writable bytes. The weight starts after eight bytes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterKey: persistent character hash
-- entryKey: nonzero character entry key
print(TryGetPerscharStateEntry(characterKey, entryKey))
```
