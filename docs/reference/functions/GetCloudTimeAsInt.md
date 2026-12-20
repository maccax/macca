---
name: GetCloudTimeAsInt
kind: function
category: CLOCK
status: stable
confidence: verified
---

# GetCloudTimeAsInt

Gives the time of this PC.

```lua
GetCloudTimeAsInt(): integer
```

## Returns

Seconds since 1970.

## Notes

Client only. The player can change it: for a deadline, use the time of the server. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetCloudTimeAsInt())
```

See also: GetUnixTimeSeconds, GetNetworkTime
