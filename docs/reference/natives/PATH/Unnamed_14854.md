---
name: Unnamed_14854
kind: native
category: PATH
status: experimental
confidence: guess
---

# Unnamed_14854

Performs a spatial lookup around an origin and returns results through two output locations.

```lua
Unnamed_14854(origin: vector3, radius: number, option: boolean, firstOut: output buffer, secondOut: output buffer): boolean
```

## Parameters

- `origin` (vector3): Origin supplied to the spatial operation. Three single-precision components. Units and coordinate frame are unresolved.
- `radius` (number): Spatial search radius. Single-precision input. Units and limits are unresolved.
- `option` (boolean): Selects an option of the operation. Observed values (0, 1).
- `firstOut` (output buffer): Writable script-owned storage. A matching output binding is required.
- `secondOut` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14854` is a placeholder. An idea? Open an issue.
