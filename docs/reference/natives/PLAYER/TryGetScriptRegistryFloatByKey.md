---
name: TryGetScriptRegistryFloatByKey
kind: native
category: PLAYER
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryFloatByKey(lookupKey, fieldKey)
```
