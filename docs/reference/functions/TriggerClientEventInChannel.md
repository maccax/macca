---
name: TriggerClientEventInChannel
kind: function
category: NETWORK
status: stable
confidence: verified
---

# TriggerClientEventInChannel

Sends an event to members of the named channel in one instance.

```lua
TriggerClientEventInChannel(eventName: string, instance: uint32, channel: string, ...: any): void
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `instance` (uint32): World instance ID in the unsigned 32-bit range.
- `channel` (string): Nonempty channel name of at most 64 bytes.
- `...` (any): Additional arguments in call order.

## Returns

No return value.

## Notes

Server only.

## Example

```lua
TriggerClientEventInChannel("example:ready", 0, "crew", true)
```

See also: JoinPlayerChannel, LeavePlayerChannel
