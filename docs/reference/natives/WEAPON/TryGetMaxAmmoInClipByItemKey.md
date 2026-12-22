---
name: TryGetMaxAmmoInClipByItemKey
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# TryGetMaxAmmoInClipByItemKey

Computes clip capacity from the item configuration and reports success.

```lua
TryGetMaxAmmoInClipByItemKey(itemKey: Hash): (boolean, integer)
```

## Parameters

- `itemKey` (Hash): Item record key.

## Returns

- `result` (boolean): Receives a four-byte integer.
- `result` (integer): Receives a four-byte integer.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetMaxAmmoInClipByItemKey(itemKey)
```
