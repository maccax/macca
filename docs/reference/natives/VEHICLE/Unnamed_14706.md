---
name: Unnamed_14706
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# Unnamed_14706

Reads a status code for a selected vehicle entry. Fallback paths return 7.

```lua
Unnamed_14706(vehicle: Vehicle, selector: integer): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved.

## Returns

Unsigned 32-bit result.

## Notes

The current result markers cannot retrieve this unsigned result. The example discards it.

Nobody knows its real name yet: `Unnamed_14706` is a placeholder. An idea? Open an issue.
