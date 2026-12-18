---
name: GetNetworkTime
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# GetNetworkTime

Reads the signed local game clock used for network timing in single-player. Both network clock queries read the same counter.

```lua
GetNetworkTime(): integer
```

## Returns

Signed 32-bit local game time in milliseconds.

## Notes

Client only. The distinct native name preserves the GetNetworkTime helper.

See also: GetTimeDifference, GetNetworkTimeAccurate
