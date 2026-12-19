---
name: GetScriptRecordValues
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetScriptRecordValues

Looks up a record by key and writes its sequence of words into a caller-owned collection.

```lua
GetScriptRecordValues(key: integer): int64
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are unresolved.

## Returns

- `output` (int64): output

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local output = GetScriptRecordValues(0)
print(output)
```
