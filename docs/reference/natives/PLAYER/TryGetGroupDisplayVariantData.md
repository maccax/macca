---
name: TryGetGroupDisplayVariantData
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetGroupDisplayVariantData

Looks up a record variant in the group registry. Zero selects the base record.

```lua
TryGetGroupDisplayVariantData(key: integer, variant: uint32): (boolean, bytes[24])
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are not known yet.
- `variant` (uint32): One-byte variant code or zero for the base record.

## Returns

- `found` (boolean): True when the game found it.
- `data` (bytes[24]): The variant.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, data = TryGetGroupDisplayVariantData(0, 0)
print(found, data)
```
