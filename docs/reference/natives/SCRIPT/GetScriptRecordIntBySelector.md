---
name: GetScriptRecordIntBySelector
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetScriptRecordIntBySelector

Reads one of four integer fields selected by codes 6, 8, 9 and 10 respectively.

```lua
GetScriptRecordIntBySelector(recordId: uint32, selector: uint32): integer
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `selector` (uint32): Integer field to read. Use 6, 8, 9 or 10.

## Returns

One of four integer fields selected by codes 6, 8, 9 and 10 respectively.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRecordIntBySelector(0, 0))
```
