---
name: IsPedRespondingToThreat
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedRespondingToThreat

Checks whether the ped is responding to a threat.

```lua
IsPedRespondingToThreat(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is responding to a threat, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(IsPedRespondingToThreat(PlayerPedId()))
```

See also: GetIsPedInDisputeWithPed, IsPedRespondingToEvent
