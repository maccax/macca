---
name: StartFindKvp
kind: function
category: KVP
status: stable
confidence: verified
---

# StartFindKvp

Opens an iterator over resource keys beginning with a prefix.

```lua
StartFindKvp(prefix: string): integer
```

## Parameters

- `prefix` (string): Prefix for the keys to enumerate. An empty string matches every key.

## Returns

Iterator handle for FindKvp and EndFindKvp.

## Notes

Client and server.

## Example

```lua
local search = StartFindKvp("ui:")
print(FindKvp(search))
EndFindKvp(search)
```

See also: FindKvp, EndFindKvp
