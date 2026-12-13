---
name: SetResourceKvpInt
kind: function
category: KVP
status: stable
confidence: verified
---

# SetResourceKvpInt

Stores a persistent integer. A numeric value is rounded down before storage.

```lua
SetResourceKvpInt(key: string, value: integer): void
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
SetResourceKvpInt("ui:page", 2)
```

See also: GetResourceKvpInt
