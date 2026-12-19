---
name: GetVehicleModColorComponents
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetVehicleModColorComponents

Reads the red, green and blue components of a vehicle mod palette entry. Each needs a separate integer output.

```lua
GetVehicleModColorComponents(modHash: Hash, redOut: int64, greenOut: int64, blueOut: int64): boolean
```

## Parameters

- `modHash` (Hash): Key of the modification containing the packed value.
- `redOut` (int64): Writable integer output for the red component from 0 to 255.
- `greenOut` (int64): Writable integer output for the green component from 0 to 255.
- `blueOut` (int64): Writable integer output for the blue component from 0 to 255.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.
