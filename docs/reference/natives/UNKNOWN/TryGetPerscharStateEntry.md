---
name: TryGetPerscharStateEntry
kind: native
category: UNKNOWN
status: stable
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

- `result` (boolean): True when the entry was found.
- `record` (bytes[16]): Sixteen writable bytes. The weight starts after eight bytes.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, record = TryGetPerscharStateEntry(characterKey, entryKey)
print(result, record)
```
