---
name: Unnamed_14955
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# Unnamed_14955

Collects vehicle-related results into two script-owned containers and reports whether either collection produced data.

```lua
Unnamed_14955(vehicle: Vehicle, selector: integer, firstOut: output buffer, secondOut: output buffer): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved.
- `firstOut` (output buffer): Writable script-owned storage. A matching output binding is required.
- `secondOut` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14955` is a placeholder. An idea? Open an issue.
