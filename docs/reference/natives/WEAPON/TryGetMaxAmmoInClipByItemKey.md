---
name: TryGetMaxAmmoInClipByItemKey
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# TryGetMaxAmmoInClipByItemKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Computes clip capacity from the item configuration and reports success.

```lua
TryGetMaxAmmoInClipByItemKey(itemKey: Hash): (boolean, integer)
```

## Parameters

- `itemKey` (Hash): Item record key.

## Returns

- `result` (boolean): True when the capacity was read.
- `result` (integer): The capacity of the clip.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetMaxAmmoInClipByItemKey(itemKey)
```
