---
name: IsPedInvestigating
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedInvestigating

Checks whether the ped is investigating a disturbance.

```lua
IsPedInvestigating(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is investigating a disturbance, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedInvestigating(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
