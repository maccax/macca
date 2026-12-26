---
name: GetWorldEventInstanceIdentifier
kind: native
category: WORLD_EVENT
status: experimental
confidence: probable
---

# GetWorldEventInstanceIdentifier

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the identifier of a world-event instance.

```lua
GetWorldEventInstanceIdentifier(worldEvent: uint32): opaque[16]
```

## Parameters

- `worldEvent` (uint32): World-event instance handle including its generation.

## Returns

16-byte identifier, or zero bytes throughout if the handle is invalid.

## Notes

World-event instances have their own lifetime.
