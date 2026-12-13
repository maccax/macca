---
name: SetResourceKvpIntNoSync
kind: function
category: KVP
status: stable
confidence: verified
---

# SetResourceKvpIntNoSync

Stores a persistent integer. A numeric value is rounded down before storage. Alias of SetResourceKvpInt.

```lua
SetResourceKvpIntNoSync(key: string, value: integer): void
```

## Parameters

- `key` (string): Key name within the current store or metadata collection.
- `value` (integer): Value in the type indicated by the signature.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
SetResourceKvpIntNoSync("ui:page", 2)
```

See also: SetResourceKvpInt
