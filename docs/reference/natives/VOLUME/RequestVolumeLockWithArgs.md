---
name: RequestVolumeLockWithArgs
kind: native
category: VOLUME
status: experimental
confidence: verified
---

# RequestVolumeLockWithArgs

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a volume lock using a descriptor. Returns a short request ID or zero on failure.

```lua
RequestVolumeLockWithArgs(descriptor: bytes[80]): uint32
```

## Parameters

- `descriptor` (bytes[80]): Block aligned to sixteen bytes with position or entity and optional collection references.

## Returns

Unsigned integer. Processes a structured volume-lock request and returns a status from its low byte.

## Notes

Experimental client call.
