---
name: TaskGotoEntityOffsetXy
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskGotoEntityOffsetXy

Builds a movement task directed at an entity, with scalar settings and mode flags.

```lua
TaskGotoEntityOffsetXy(arg1: bytes[16], arg2: Entity, arg3: integer, arg4: number, arg5: number, arg6: number, arg7: number, arg8: integer): void
```

## Parameters

- `arg1` (bytes[16]): Packed record. The field layout is unconfirmed.
- `arg2` (Entity): Live entity reference. Its subtype is unconfirmed.
- `arg3` (integer): 32-bit integer. Its domain is unconfirmed.
- `arg4` (number): Single-precision value. Its unit and bounds are unknown.
- `arg5` (number): Single-precision value. Its unit and bounds are unknown.
- `arg6` (number): Single-precision value. Its unit and bounds are unknown.
- `arg7` (number): Single-precision value. Its unit and bounds are unknown. Observed: 1.0.
- `arg8` (integer): 32-bit integer. Its domain is unconfirmed.

## Returns

No return value.
