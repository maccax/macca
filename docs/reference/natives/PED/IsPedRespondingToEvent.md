---
name: IsPedRespondingToEvent
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedRespondingToEvent

Tests whether the ped is responding to the event type.

```lua
IsPedRespondingToEvent(ped: Ped, eventOrdinal: integer): boolean
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `eventOrdinal` (integer): Internal event ordinal used by this operation.

## Returns

True if the ped is responding.
