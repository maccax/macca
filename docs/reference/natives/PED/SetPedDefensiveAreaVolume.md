---
name: SetPedDefensiveAreaVolume
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedDefensiveAreaVolume

Assigns a defensive volume to the ped.

```lua
SetPedDefensiveAreaVolume(ped: Ped, volumeId: integer, areaOptionA: boolean = false, areaOptionB: boolean = false, areaOptionC: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `volumeId` (integer): Handle of an existing spatial volume.
- `areaOptionA` (boolean): Additional area a switch. The effect of each state is unresolved.
- `areaOptionB` (boolean): Additional area b switch. The effect of each state is unresolved.
- `areaOptionC` (boolean): Additional area c switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
SetPedDefensiveAreaVolume(PlayerPedId(), zone, true, true, true)
```

See also: DoesEntityExist, IsEntityAPed
