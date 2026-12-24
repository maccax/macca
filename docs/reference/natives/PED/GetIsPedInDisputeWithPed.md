---
name: GetIsPedInDisputeWithPed
kind: native
category: PED
status: stable
confidence: strong
---

# GetIsPedInDisputeWithPed

Checks for a dispute involving the ped. A zero target accepts any opponent, and some states can return true without checking the second ped.

```lua
GetIsPedInDisputeWithPed(ped: Ped, targetPed: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.

## Returns

true if the ped is in a dispute with the other ped, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 0: with anybody
print(GetIsPedInDisputeWithPed(PlayerPedId(), 0))
```

See also: IsPedRespondingToThreat, IsPedRespondingToEvent
