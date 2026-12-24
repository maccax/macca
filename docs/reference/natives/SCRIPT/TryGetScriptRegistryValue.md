---
name: TryGetScriptRegistryValue
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# TryGetScriptRegistryValue

Looks up an eight-byte value by key in the current registry.

```lua
TryGetScriptRegistryValue(recordKey: uint32): (boolean, int64)
```

## Parameters

- `recordKey` (uint32): Key used to look up the record. Unsigned integer input. Its valid application range is unresolved.

## Returns

- `found` (boolean): True when the game found it.
- `value` (int64): The value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = TryGetScriptRegistryValue(0)
print(found, value)
```
