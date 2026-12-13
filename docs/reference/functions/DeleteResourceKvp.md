---
name: DeleteResourceKvp
kind: function
category: KVP
status: stable
confidence: verified
---

# DeleteResourceKvp

Deletes a key from the resource’s persistent store.

```lua
DeleteResourceKvp(key: string): void
```

## Parameters

- `key` (string): Key name within the current store or metadata collection.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
DeleteResourceKvp("ui:theme")
```

See also: StartFindKvp
