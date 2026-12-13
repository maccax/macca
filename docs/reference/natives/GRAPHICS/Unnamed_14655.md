---
name: Unnamed_14655
kind: native
category: GRAPHICS
status: experimental
confidence: guess
---

# Unnamed_14655

Submits a spatial particle-effect request and clears the pending particle asset selection. The adapter always returns zero.

```lua
Unnamed_14655(effectId: integer, origin: vector3, target: bytes[16], scale: number, firstOption: boolean, secondOption: boolean, thirdOption: boolean, selector: integer): int64
```

## Parameters

- `effectId` (integer): Selects the effect to process. Signed 32-bit input. Its valid application range is unresolved.
- `origin` (vector3): Origin supplied to the spatial operation. Three single-precision components. Units and coordinate frame are unresolved.
- `target` (bytes[16]): Inline 16-byte record. The internal layout is unresolved.
- `scale` (number): Scale passed to the spatial operation. Single-precision input. Units and limits are unresolved.
- `firstOption` (boolean): Switch accepting true or false. Observed values (0).
- `secondOption` (boolean): Switch accepting true or false. Observed values (0).
- `thirdOption` (boolean): Switch accepting true or false. Observed values (0).
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved. Observed values (0).

## Returns

Constant zero in an eight-byte result slot. No observed caller uses it.

Nobody knows its real name yet: `Unnamed_14655` is a placeholder. An idea? Open an issue.
