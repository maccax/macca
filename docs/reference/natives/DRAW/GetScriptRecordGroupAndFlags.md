---
name: GetScriptRecordGroupAndFlags
kind: native
category: DRAW
status: stable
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

- `result` (boolean): True, even when only the default values are available.
- `result` (bytes[16]): Buffer with three meaningful words, key, associated mask and effective flags.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local done, record = GetScriptRecordGroupAndFlags(recordId)
print(done, record)
```
