---
name: Unnamed_14769
kind: native
category: PED
status: experimental
confidence: strong
---

# Unnamed_14769

Tests whether the point lies strictly inside a sphere associated with the character. Selects one of two radii and optionally bypasses the state check.

```lua
Unnamed_14769(ped: Ped, point: vector3, useSecondRadius: boolean, bypassCheck: boolean): boolean
```

## Parameters

- `ped` (Ped): Live character reference.
- `point` (vector3): Point to test in the coordinate system of the sphere centre.
- `useSecondRadius` (boolean): Selects which of the two sphere radii to use. Observed literals include 1, 0.
- `bypassCheck` (boolean): True skips the additional check. Observed literals include 0, 1.

## Returns

True if the point lies strictly inside a sphere associated with the character.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14769` is a placeholder. An idea? Open an issue.
