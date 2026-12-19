---
name: IsScriptRecordBitSet
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# IsScriptRecordBitSet

Reads one indexed flag, using groups of 32 bits within the selected record.

```lua
IsScriptRecordBitSet(recordId: uint32, bitIndex: uint32): boolean
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `bitIndex` (uint32): Bit position in the record bitset.

## Returns

Boolean result of the operation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScriptRecordBitSet(0, 0))
```
