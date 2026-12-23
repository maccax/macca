---
name: GetPedDefensiveVolume
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedDefensiveVolume

Reads the identifier of a defensive volume assigned to the ped.

```lua
GetPedDefensiveVolume(ped: Ped, areaOption: boolean = false): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

Identifier of a defensive volume assigned to the ped.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedDefensiveVolume(PlayerPedId(), true))
```

See also: DoesEntityExist, IsEntityAPed
