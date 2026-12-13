---
name: IsGuardPedInvestigating
kind: native
category: LAW
status: experimental
confidence: strong
---

# IsGuardPedInvestigating

Checks the guard’s investigation state, optionally accepting an additional flagged state.

```lua
IsGuardPedInvestigating(ped: Ped, includeFlagged: boolean): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `includeFlagged` (boolean): True accepts an additional guard-state flag before consulting the investigation task.

## Returns

True if the matching investigation state is active.

## Notes

Client only.

See also: AreAnyLawPedsInvestigating, AreLawPedsEnabledForTrain
