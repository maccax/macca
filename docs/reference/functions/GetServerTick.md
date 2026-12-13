---
name: GetServerTick
kind: function
category: NETWORK
status: stable
confidence: verified
---

# GetServerTick

Reads the server tick from the current network time sample.

```lua
GetServerTick(): integer?
```

## Returns

Server tick number, or nil before synchronization.

## Notes

Client and server.

## Example

```lua
print(GetServerTick())
```

See also: GetNetworkTime
