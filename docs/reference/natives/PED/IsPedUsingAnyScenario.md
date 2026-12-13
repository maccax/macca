---
name: IsPedUsingAnyScenario
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedUsingAnyScenario

Checks for an active scenario. The switch admits a second scenario-state bit.

```lua
IsPedUsingAnyScenario(ped: Ped, includeSecondary: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `includeSecondary` (boolean): true also accepts the secondary scenario state. false requires the primary state. Observed values include false, true.

## Returns

true if an active scenario is detected, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
