---
name: TriggerClientEventNear
kind: function
category: NETWORK
status: stable
confidence: verified
---

# TriggerClientEventNear

Sends the event to nearby players in the specified world instance.

```lua
TriggerClientEventNear(eventName: string, instance: uint32, x: number, y: number, z: number, radius: number, ...: any): void
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `instance` (uint32): World instance ID in the unsigned 32-bit range.
- `x` (number): X world coordinate in world distance units.
- `y` (number): Y world coordinate in world distance units.
- `z` (number): Z world coordinate in world distance units.
- `radius` (number): Search radius from 0 to 2048 world units around x, y, z.
- `...` (any): Additional arguments in call order.

## Returns

No return value.

## Notes

Server only. Each coordinate must be finite and at most 1 billion in magnitude.

## Example

```lua
TriggerClientEventNear("example:arrival", 0, 10, 20, 5, 25, true)
```

See also: GetNetworkTime
