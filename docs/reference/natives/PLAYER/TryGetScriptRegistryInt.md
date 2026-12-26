---
name: TryGetScriptRegistryInt
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, signedOut = TryGetScriptRegistryInt(0)
print(result, signedOut)
```
