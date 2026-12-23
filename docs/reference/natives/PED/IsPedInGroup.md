---
name: IsPedInGroup
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedInGroup

Checks whether the ped belongs to a group.

```lua
IsPedInGroup(ped: Ped, groupOption: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `groupOption` (boolean): true includes an alternative membership lookup when the primary group lookup fails. Observed values include false.

## Returns

true if the ped belongs to a group, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedInGroup(PlayerPedId(), true))
```

See also: DoesEntityExist, IsEntityAPed
