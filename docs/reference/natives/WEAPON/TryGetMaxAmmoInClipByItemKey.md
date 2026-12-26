---
name: TryGetMaxAmmoInClipByItemKey
kind: native
category: WEAPON
status: stable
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

- `result` (boolean): True when the capacity was read.
- `result` (integer): The capacity of the clip.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, rounds = TryGetMaxAmmoInClipByItemKey(itemKey)
if found then print(rounds) end
```
