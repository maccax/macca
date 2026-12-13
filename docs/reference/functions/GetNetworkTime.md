---
name: GetNetworkTime
kind: function
category: NETWORK
status: stable
confidence: verified
---

# GetNetworkTime

Reads the synchronized network clock when available.

```lua
GetNetworkTime(): integer?
```

## Returns

Network time in milliseconds, or nil.

## Notes

Client and server.

## Example

```lua
local ms = GetNetworkTime()
if ms then print(ms) end
```

See also: GetServerTick
