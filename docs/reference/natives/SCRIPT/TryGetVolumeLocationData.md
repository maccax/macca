---
name: TryGetVolumeLocationData
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TryGetVolumeLocationData

Looks up location data including a position and angle. Returns true when the data was found.

```lua
TryGetVolumeLocationData(volumeId: integer): (boolean, bytes[40])
```

## Parameters

- `volumeId` (integer): Location key or associated volume ID.

## Returns

- `result` (boolean): result
- `location` (bytes[40]): location

## Notes

Experimental client call.

See also: GetIdOfThisThread
