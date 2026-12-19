---
name: TryGetGroupParameterInt
kind: native
category: AUDIO
status: stable
confidence: verified
---

# TryGetGroupParameterInt

Looks up a group parameter by two keys and copies its integer on success.

```lua
TryGetGroupParameterInt(groupKey: integer, entryKey: integer): (boolean, integer)
```

## Parameters

- `groupKey` (integer): Parameter group key.
- `entryKey` (integer): Parameter key within that group.

## Returns

- `result` (boolean): result
- `result` (integer): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = TryGetGroupParameterInt(0, 0)
print(result, result)
```
