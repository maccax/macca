---
name: GetNetworkTimeNative
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# GetNetworkTimeNative

Reads the signed local game clock used for network timing in single-player. Both network clock queries read the same counter.

```lua
GetNetworkTimeNative(): integer
```

## Returns

Signed 32-bit local game time in milliseconds.

## Notes

Client only. The distinct native name preserves the GetNetworkTime helper.

See also: GetTimeDifference, GetNetworkTimeAccurate
