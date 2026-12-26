---
name: GetScriptRecordValues
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetScriptRecordValues

Looks up a record by key and returns its values.

```lua
GetScriptRecordValues(key: integer): int64
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are not known yet.

## Returns

- `values` (int64): The values of the record.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local values = GetScriptRecordValues(0)
print(values)
```
