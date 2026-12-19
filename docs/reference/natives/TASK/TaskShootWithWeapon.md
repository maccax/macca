---
name: TaskShootWithWeapon
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskShootWithWeapon

Assigns a shooting task described by the supplied weapon-task data.

```lua
TaskShootWithWeapon(ped: Ped, shootingData: bytes[104]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `shootingData` (bytes[104]): Target, aiming points, duration and firing settings.

## Returns

No return value.

## Notes

Client only. The weapon-task descriptor includes multiple references and option fields. A complete, valid descriptor is required.
