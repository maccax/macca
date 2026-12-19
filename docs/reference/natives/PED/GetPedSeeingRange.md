---
name: GetPedSeeingRange
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedSeeingRange

Reads the ped's sight range.

```lua
GetPedSeeingRange(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's sight range.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedSeeingRange(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
