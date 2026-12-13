---
name: GlobalState:set
kind: function
category: NETWORK
status: stable
confidence: verified
---

# GlobalState:set

Sets a shared key on the server for clients to read through GlobalState.

```lua
GlobalState:set(key: string, value: any): void
```

## Parameters

- `key` (string): Key name within the current store or metadata collection.
- `value` (any): Value in the type indicated by the signature.

## Returns

No return value.

## Notes

Server only. Clients read GlobalState[key]. An extra replication flag is ignored.

## Example

```lua
GlobalState:set("exampleReady", true)
```

See also: GetNetworkTime
