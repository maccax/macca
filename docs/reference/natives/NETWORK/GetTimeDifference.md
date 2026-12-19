---
name: GetTimeDifference
kind: native
category: NETWORK
status: stable
confidence: verified
---

# GetTimeDifference

Computes endTime minus startTime as a signed 32-bit difference, including clock wraparound. Works in single-player.

```lua
GetTimeDifference(startTime: integer, endTime: integer): integer
```

## Parameters

- `startTime` (integer): Starting reading of a 32-bit clock. The local network clock measures milliseconds of game time.
- `endTime` (integer): Ending reading of the same clock, in the same units as startTime.

## Returns

Signed difference in milliseconds for readings from either network clock.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTimeDifference(0, 0))
```

See also: GetNetworkTime, GetNetworkTimeAccurate
