---
name: IsPedUsingThisScenario
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedUsingThisScenario

Checks whether the active scenario matches the supplied scenario identifier.

```lua
IsPedUsingThisScenario(ped: Ped, scenarioId: int64): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `scenarioId` (int64): 64-bit identifier of the scenario to match.

## Returns

true if the active scenario matches the supplied scenario identifier, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedUsingThisScenario(PlayerPedId(), 0))
```

See also: DoesEntityExist, IsEntityAPed
