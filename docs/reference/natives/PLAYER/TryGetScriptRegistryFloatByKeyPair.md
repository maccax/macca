---
name: TryGetScriptRegistryFloatByKeyPair
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryFloatByKeyPair

Reads a floating-point value by field and key pair. Returns false and leaves the output unchanged if missing.

```lua
TryGetScriptRegistryFloatByKeyPair(scopeKey: integer, subKey: integer, fieldKey: Hash): (boolean, number)
```

## Parameters

- `scopeKey` (integer): High part of the composite key.
- `subKey` (integer): Signed low part added to the shifted high part.
- `fieldKey` (Hash): Key of the requested field.

## Returns

- `result` (boolean): Reads a floating-point value by field and key pair. Returns false and leaves the output unchanged if missing.
- `floatOut` (number): Receives the matching floating-point value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryFloatByKeyPair(scopeKey, subKey, fieldKey)
```
