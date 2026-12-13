---
name: SetResourceKvpNoSync
kind: function
category: KVP
status: stable
confidence: verified
---

# SetResourceKvpNoSync

Stores a persistent string for this resource and side. Alias of SetResourceKvp.

```lua
SetResourceKvpNoSync(key: string, value: string): void
```

## Parameters

- `key` (string): Key name within the current store or metadata collection.
- `value` (string): Value in the type indicated by the signature.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
SetResourceKvpNoSync("ui:theme", "dark")
```

See also: SetResourceKvp
