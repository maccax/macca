---
name: RefreshPedArmourProfile
kind: native
category: PED
status: experimental
confidence: strong
---

# RefreshPedArmourProfile

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Refreshes armour zones from the ped's profile.

```lua
RefreshPedArmourProfile(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetArmourProfile(PlayerPedId(), 'STANDARD_PLAYER_ARMOUR')
RefreshPedArmourProfile(PlayerPedId())
```
