---
name: TryGetPerscharStateEntry
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# TryGetPerscharStateEntry

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterKey: persistent character hash
-- entryKey: nonzero character entry key
print(TryGetPerscharStateEntry(characterKey, entryKey))
```
