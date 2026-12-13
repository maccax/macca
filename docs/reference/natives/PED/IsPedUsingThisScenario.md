---
name: IsPedUsingThisScenario
kind: native
category: PED
status: experimental
confidence: probable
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

Experimental.

See also: DoesEntityExist, IsEntityAPed
