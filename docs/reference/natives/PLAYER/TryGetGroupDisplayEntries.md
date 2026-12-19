---
name: TryGetGroupDisplayEntries
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetGroupDisplayEntries

Looks up a group registry record and its associated entries. Failure clears the output.

```lua
TryGetGroupDisplayEntries(key: integer): (boolean, bytes[16])
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are unresolved.

## Returns

- `result` (boolean): result
- `output` (bytes[16]): output

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, output = TryGetGroupDisplayEntries(0)
print(result, output)
```
