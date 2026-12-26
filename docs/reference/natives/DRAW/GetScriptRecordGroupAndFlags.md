---
name: GetScriptRecordGroupAndFlags
kind: native
category: DRAW
status: experimental
confidence: strong
---

# GetScriptRecordGroupAndFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the associated key, its mask and the effective flags. Returns true even when only defaults are available.

```lua
GetScriptRecordGroupAndFlags(recordId: uint32): (boolean, bytes[16])
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.

## Returns

- `result` (boolean): True, even when only the default values are available.
- `result` (bytes[16]): Buffer with three meaningful words, key, associated mask and effective flags.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
print(GetScriptRecordGroupAndFlags(recordId))
```
