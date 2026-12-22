---
name: GetNetworkTimeStatus
kind: function
category: NETWORK
status: stable
confidence: verified
---

# GetNetworkTimeStatus

Tells how much the network clock can be trusted.

```lua
GetNetworkTimeStatus(): integer?, integer, integer, integer, boolean, integer
```

## Returns

nil without a synchronized clock. Otherwise: the network time (ms), the age of the last measure (ms), the round trip (ms), the uncertainty (ms), true while the clock is followed, and the correction still being applied (ms).

## Notes

Client and server.

## Example

```lua
local now, age, roundTrip, uncertainty, live = GetNetworkTimeStatus()
if now and live then print(now, roundTrip, uncertainty) end
```

See also: GetNetworkTime, GetServerTick
