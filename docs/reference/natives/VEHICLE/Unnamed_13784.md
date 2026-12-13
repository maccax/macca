---
name: Unnamed_13784
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# Unnamed_13784

Populates a caller-owned array with the vehicle's 32-bit tag hashes.

```lua
Unnamed_13784(vehicle: Vehicle, tags: output pointer): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `tags` (output pointer): Writable output storage in position 2. Its exact role is unresolved. The observed memory access extends at least 8 bytes from the base.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_13784` is a placeholder. An idea? Open an issue.
