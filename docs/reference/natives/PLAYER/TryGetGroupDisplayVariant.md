---
name: TryGetGroupDisplayVariant
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetGroupDisplayVariant

Looks up the group display variant and writes its code to the first byte. Writes zero on failure.

```lua
TryGetGroupDisplayVariant(displayKey: uint32): (boolean, bytes[8])
```

## Parameters

- `displayKey` (uint32): Group display key.

## Returns

- `result` (boolean): Looks up the group display variant and writes its code to the first byte. Writes zero on failure.
- `variantOut` (bytes[8]): Output buffer with only its first byte populated.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, variantOut = TryGetGroupDisplayVariant(0)
print(result, variantOut)
```
