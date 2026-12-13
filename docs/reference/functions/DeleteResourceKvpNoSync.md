---
name: DeleteResourceKvpNoSync
kind: function
category: KVP
status: stable
confidence: verified
---

# DeleteResourceKvpNoSync

Deletes a key from the resource’s persistent store. Alias of DeleteResourceKvp.

```lua
DeleteResourceKvpNoSync(key: string): void
```

## Parameters

- `key` (string): Key name within the current store or metadata collection.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
DeleteResourceKvpNoSync("ui:theme")
```

See also: DeleteResourceKvp
