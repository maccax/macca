---
name: AddShockingEventAtPosition
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# AddShockingEventAtPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests an event that may trigger reactions from bystanders and returns its ID.

```lua
AddShockingEventAtPosition(eventType: integer, position: vector3, duration: number, effectValueA: number, effectValueB: number, effectValueC: number, effectValueD: number, effectValueE: number, effectValueF: number, offset: vector3, effectValueG: number, eventOptionA: integer, eventOptionB: integer): integer
```

## Parameters

- `eventType` (integer): Event type code.
- `position` (vector3): Base position in the world.
- `duration` (number): First real value, likely a duration. Unit unknown.
- `effectValueA` (number): Event setting 2. Its meaning is unknown.
- `effectValueB` (number): Event setting 3. Its meaning is unknown.
- `effectValueC` (number): Event setting 4. Its meaning is unknown.
- `effectValueD` (number): Event setting 5. Its meaning is unknown. -1 was observed.
- `effectValueE` (number): Event setting 6. Its meaning is unknown. -1 was observed.
- `effectValueF` (number): Event setting 7. Its meaning is unknown. -1 was observed.
- `offset` (vector3): Offset added to the base position.
- `effectValueG` (number): Event setting 8. Its meaning is unknown. -1 was observed.
- `eventOptionA` (integer): First final selector. A value of -1 was observed.
- `eventOptionB` (integer): Second final selector. A value of -1 was observed.

## Returns

Signed 32-bit result.
