---
name: GetScriptRecordGroupAndFlags
kind: native
category: DRAW
status: experimental
confidence: strong
---

# GetScriptRecordGroupAndFlags

Reads the associated key, its mask and the effective flags. Returns true even when only defaults are available.

```lua
GetScriptRecordGroupAndFlags(recordId: uint32): (boolean, bytes[16])
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.

## Returns

- `result` (boolean): Buffer with three meaningful words, key, associated mask and effective flags.
- `result` (bytes[16]): Buffer with three meaningful words, key, associated mask and effective flags.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
print(GetScriptRecordGroupAndFlags(recordId))
```
