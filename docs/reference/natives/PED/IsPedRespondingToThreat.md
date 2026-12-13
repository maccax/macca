---
name: IsPedRespondingToThreat
kind: native
category: PED
status: experimental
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

Client only.

See also: GetIsPedInDisputeWithPed, IsPedRespondingToEvent
