---
name: GetNetworkTimeAccurate
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# GetNetworkTimeAccurate

Reads the same local counter as the regular network clock in single-player.

```lua
GetNetworkTimeAccurate(): integer
```

## Returns

Signed 32-bit local game time in milliseconds.

## Notes

Client only.

See also: GetTimeDifference, GetNetworkTimeNative
