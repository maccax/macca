---
name: TaskEveryoneLeaveVehicle
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskEveryoneLeaveVehicle

Tells all occupants to leave the vehicle.

```lua
TaskEveryoneLeaveVehicle(vehicle: Vehicle, exitOption: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `exitOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
