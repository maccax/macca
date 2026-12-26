---
name: TryGetContextEntryData
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TryGetContextEntryData

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up an entry by context, type and index or with its reference. On success writes the data after an eight-byte header.

```lua
TryGetContextEntryData(contextId: integer, entryType: integer, index: integer, reference: bytes[16], output: bytes[48]): (boolean, bytes[48])
```

## Parameters

- `contextId` (integer): Identifier of the context to inspect.
- `entryType` (integer): Entry type from 0 to 16, types 1 and 2 observed.
- `index` (integer): Zero-based index below the entry count.
- `reference` (bytes[16]): Optional sixteen-byte reference, zero for indexed lookup.
- `output` (bytes[48]): Initialized record whose first eight bytes are preserved.

## Returns

- `result` (boolean): Looks up an entry by context, type and index or with its reference. On success writes the data after an eight-byte header.
- `output` (bytes[48]): Initialized record whose first eight bytes are preserved.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- contextId: identifier of the context to inspect
-- entryType: entry type from 0 to 16, types 1 and 2 observed
-- index: zero-based index below the entry count
-- reference: optional sixteen-byte reference, zero for indexed lookup
-- output: initialized record whose first eight bytes are preserved
print(TryGetContextEntryData(contextId, entryType, index, reference, output))
```
