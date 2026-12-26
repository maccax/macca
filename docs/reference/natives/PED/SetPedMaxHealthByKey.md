---
name: SetPedMaxHealthByKey
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMaxHealthByKey

Adjusts the maximum for one entry in the ped's health profile.

```lua
SetPedMaxHealthByKey(ped: Ped, maximum: number, healthKey: Hash): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `maximum` (number): Requested positive maximum health for this entry.
- `healthKey` (Hash): Existing key in the health profile, matched by equality.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedMaxHealthByKey(PlayerPedId(), 1.0, healthKey)
```
