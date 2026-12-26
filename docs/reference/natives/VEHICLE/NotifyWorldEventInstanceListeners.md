---
name: NotifyWorldEventInstanceListeners
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# NotifyWorldEventInstanceListeners

Notifies event listeners once per instance activation. An immediate repeat does nothing.

```lua
NotifyWorldEventInstanceListeners(worldEvent: uint32): void
```

## Parameters

- `worldEvent` (uint32): Live handle returned by event enumeration.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
NotifyWorldEventInstanceListeners(0)
```
