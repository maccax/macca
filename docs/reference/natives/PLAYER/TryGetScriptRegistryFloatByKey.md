---
name: TryGetScriptRegistryFloatByKey
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetScriptRegistryFloatByKey

Reads a floating-point value by field and single key. Returns false and leaves the output unchanged if missing.

```lua
TryGetScriptRegistryFloatByKey(lookupKey: integer, fieldKey: Hash): (boolean, number)
```

## Parameters

- `lookupKey` (integer): Integer lookup key for the entry.
- `fieldKey` (Hash): Key of the requested field.

## Returns

- `result` (boolean): Reads a floating-point value by field and single key. Returns false and leaves the output unchanged if missing.
- `floatOut` (number): Receives the matching floating-point value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, floatOut = TryGetScriptRegistryFloatByKey(0, fieldKey)
print(result, floatOut)
```
