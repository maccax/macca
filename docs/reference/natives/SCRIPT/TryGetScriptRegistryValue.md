---
name: TryGetScriptRegistryValue
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# TryGetScriptRegistryValue

Looks up an eight-byte value by key in the current registry. Writes the output on success.

```lua
TryGetScriptRegistryValue(recordKey: uint32): (boolean, int64)
```

## Parameters

- `recordKey` (uint32): Key used to look up the record. Unsigned integer input. Its valid application range is unresolved.

## Returns

- `result` (boolean): result
- `value` (int64): value

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, value = TryGetScriptRegistryValue(0)
print(result, value)
```
