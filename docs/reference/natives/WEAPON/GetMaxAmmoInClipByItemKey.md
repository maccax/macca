---
name: GetMaxAmmoInClipByItemKey
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetMaxAmmoInClipByItemKey

Computes magazine capacity from the ped and item key.

```lua
GetMaxAmmoInClipByItemKey(ped: Ped, itemKey: integer): integer
```

## Parameters

- `ped` (Ped): Ped whose component is accessed.
- `itemKey` (integer): Item definition key.

## Returns

Signed 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetMaxAmmoInClipByItemKey(PlayerPedId(), 0))
```
