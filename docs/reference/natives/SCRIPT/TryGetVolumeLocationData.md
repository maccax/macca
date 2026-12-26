---
name: TryGetVolumeLocationData
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TryGetVolumeLocationData

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up location data including a position and angle. Returns true when the data was found.

```lua
TryGetVolumeLocationData(volumeId: integer): (boolean, bytes[40])
```

## Parameters

- `volumeId` (integer): Location key or associated volume ID.

## Returns

- `result` (boolean): Not described yet.
- `location` (bytes[40]): Not described yet.

## Notes

Experimental client call.

See also: GetIdOfThisThread
