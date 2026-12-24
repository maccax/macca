---
name: TryGetGroupParameterInt
kind: native
category: AUDIO
status: stable
confidence: verified
---

# TryGetGroupParameterInt

Looks up a whole number of a group by two keys.

```lua
TryGetGroupParameterInt(groupKey: integer, entryKey: integer): (boolean, integer)
```

## Parameters

- `groupKey` (integer): Parameter group key.
- `entryKey` (integer): Parameter key within that group.

## Returns

- `found` (boolean): True when the game found it.
- `value` (integer): The parameter.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = TryGetGroupParameterInt(0, 0)
print(found, value)
```
