---
name: GetGroupLeaderFromPed
kind: native
category: PED
status: stable
confidence: verified
---

# GetGroupLeaderFromPed

Returns the leader of the ped's group or a null handle if the lookup fails.

```lua
GetGroupLeaderFromPed(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Returns the associated entity resolved through the ped's interaction component, or a null reference.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetGroupLeaderFromPed(PlayerPedId()))
```
