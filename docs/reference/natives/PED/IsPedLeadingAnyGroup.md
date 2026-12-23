---
name: IsPedLeadingAnyGroup
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedLeadingAnyGroup

Checks whether the ped leads a group.

```lua
IsPedLeadingAnyGroup(ped: Ped, groupOption: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `groupOption` (boolean): Additional group switch. The effect of each state is unresolved.

## Returns

true if the ped leads a group, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedLeadingAnyGroup(PlayerPedId(), true))
```

See also: DoesEntityExist, IsEntityAPed
