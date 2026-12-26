---
name: TryGetScenarioPointRotation
kind: native
category: TASK
status: experimental
confidence: verified
---

# TryGetScenarioPointRotation

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up the full rotation of the scenario point. Clears the output if no rotation is found.

```lua
TryGetScenarioPointRotation(pointRef: bytes[16]): (boolean, vector3)
```

## Parameters

- `pointRef` (bytes[16]): Complete sixteen-byte scenario point reference.

## Returns

- `result` (boolean): Not described yet.
- `rotation` (vector3): Not described yet.

## Notes

Client only.
