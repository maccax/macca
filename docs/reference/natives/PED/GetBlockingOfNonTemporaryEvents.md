---
name: GetBlockingOfNonTemporaryEvents
kind: native
category: PED
status: experimental
confidence: strong
---

# GetBlockingOfNonTemporaryEvents

Reads the ped's non-temporary event blocking state.

```lua
GetBlockingOfNonTemporaryEvents(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.

## Returns

True when blocking is enabled.
