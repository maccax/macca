---
name: GetPedEffectiveMaxHealthByKey
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedEffectiveMaxHealthByKey

Reads the effective maximum for a health entry. Returns -1 if the ped or key is missing.

```lua
GetPedEffectiveMaxHealthByKey(ped: Ped, healthKey: Hash): number
```

## Parameters

- `ped` (Ped): Current ped handle.
- `healthKey` (Hash): Existing key in the health profile, matched by equality.

## Returns

Reads the effective maximum for a health entry. Returns -1 if the ped or key is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedEffectiveMaxHealthByKey(PlayerPedId(), healthKey))
```
