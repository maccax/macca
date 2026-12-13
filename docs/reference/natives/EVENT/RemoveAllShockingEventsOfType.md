---
name: RemoveAllShockingEventsOfType
kind: native
category: EVENT
status: experimental
confidence: strong
---

# RemoveAllShockingEventsOfType

Removes eligible shocking events matching one ordinal.

```lua
RemoveAllShockingEventsOfType(eventOrdinal: integer, restrictOwner: boolean): void
```

## Parameters

- `eventOrdinal` (integer): Internal event ordinal used by this operation.
- `restrictOwner` (boolean): True also checks the entry's ownership before removal.

## Returns

No return value.
