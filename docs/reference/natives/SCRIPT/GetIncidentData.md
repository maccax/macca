---
name: GetIncidentData
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetIncidentData

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Copies data from a resolved incident into the supplied record. An option skips a state check.

```lua
GetIncidentData(incidentId: integer, bypassCheck: boolean): (boolean, bytes[112])
```

## Parameters

- `incidentId` (integer): ID of the incident to inspect.
- `bypassCheck` (boolean): True skips the additional check.

## Returns

- `result` (boolean): Not described yet.
- `dataOut` (bytes[112]): Not described yet.

## Notes

Experimental client call.
