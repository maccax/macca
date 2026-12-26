---
name: NotifyWorldEventInstanceListeners
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# NotifyWorldEventInstanceListeners

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Notifies event listeners once per instance activation. An immediate repeat does nothing.

```lua
NotifyWorldEventInstanceListeners(worldEvent: uint32): void
```

## Parameters

- `worldEvent` (uint32): Live handle returned by event enumeration.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
NotifyWorldEventInstanceListeners(worldEvent)
```
