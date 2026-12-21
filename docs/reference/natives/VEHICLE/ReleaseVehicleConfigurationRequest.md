---
name: ReleaseVehicleConfigurationRequest
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# ReleaseVehicleConfigurationRequest

Releases a temporary vehicle configuration request.

```lua
ReleaseVehicleConfigurationRequest(requestId: integer): void
```

## Parameters

- `requestId` (integer): Temporary request ID allocated for this configuration.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ReleaseVehicleConfigurationRequest(requestId)
```
