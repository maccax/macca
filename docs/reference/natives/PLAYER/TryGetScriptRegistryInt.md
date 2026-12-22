---
name: TryGetScriptRegistryInt
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryInt

Copies a 32-bit value from the record and returns true if found. The meaning of this value is unknown.

```lua
TryGetScriptRegistryInt(registryKey: uint32): (boolean, integer)
```

## Parameters

- `registryKey` (uint32): Record key in the registry.

## Returns

- `result` (boolean): Copies a 32-bit value from the record and returns true if found. The meaning of this value is unknown.
- `signedOut` (integer): Receives the 32-bit integer on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryInt(registryKey)
```
