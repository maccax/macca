---
name: GetNetworkTimeAccurate
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# GetNetworkTimeAccurate

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the same local counter as the regular network clock in single-player.

```lua
GetNetworkTimeAccurate(): integer
```

## Returns

Signed 32-bit local game time in milliseconds.

## Notes

Client only.

See also: GetTimeDifference, GetNetworkTime
