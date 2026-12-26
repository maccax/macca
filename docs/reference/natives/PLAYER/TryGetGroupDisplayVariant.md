---
name: TryGetGroupDisplayVariant
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetGroupDisplayVariant

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- displayKey: group display key
print(TryGetGroupDisplayVariant(displayKey))
```
