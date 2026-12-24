---
name: RefreshPedArmourProfile
kind: native
category: PED
status: experimental
confidence: strong
---

# RefreshPedArmourProfile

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
