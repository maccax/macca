---
name: SetResourceKvp
kind: function
category: KVP
status: stable
confidence: verified
---

# SetResourceKvp

Stores a persistent string for this resource and side.

```lua
SetResourceKvp(key: string, value: string): void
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
SetResourceKvp("ui:theme", "dark")
```

See also: GetResourceKvpString
