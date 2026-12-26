---
name: RegisterFlowFlagForThread
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# RegisterFlowFlagForThread

Processes a progress flag registration and stores the supplied thread ID when nonzero. The exact meaning of the result is unknown.

```lua
RegisterFlowFlagForThread(record: bytes[24]): uint32
```

## Parameters

- `record` (bytes[24]): Six 32-bit words, starting with the flag key and ending with the optional thread ID.

## Returns

What this number means is not known, and this call throws it away.

## Notes

Experimental client call. The client has no matching result marker. This call discards the result.
