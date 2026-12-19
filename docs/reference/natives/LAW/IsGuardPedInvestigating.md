---
name: IsGuardPedInvestigating
kind: native
category: LAW
status: stable
confidence: strong
---

# IsGuardPedInvestigating

Checks the guard's investigation state, optionally accepting an additional flagged state.

```lua
IsGuardPedInvestigating(ped: Ped, includeFlagged: boolean): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `includeFlagged` (boolean): True accepts an additional guard-state flag before consulting the investigation task.

## Returns

True if the matching investigation state is active.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsGuardPedInvestigating(PlayerPedId(), true))
```

See also: AreAnyLawPedsInvestigating, AreLawPedsEnabledForTrain
