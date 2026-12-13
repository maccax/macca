---
name: RemoveCoverPoint
kind: native
category: TASK
status: experimental
confidence: strong
---

# RemoveCoverPoint

Removes a scripted cover point.

```lua
RemoveCoverPoint(coverId: integer): void
```

## Parameters

- `coverId` (integer): Script identifier of an existing cover point.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. Remove a cover point belonging to the active script.
