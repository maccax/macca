---
name: FindKvp
kind: function
category: KVP
status: stable
confidence: verified
---

# FindKvp

Reads the next matching resource key.

```lua
FindKvp(handle: integer): string?
```

## Parameters

- `handle` (integer): Key search handle returned by StartFindKvp.

## Returns

Key or nil when the iterator is exhausted.

## Notes

Client and server.

## Example

```lua
local h = StartFindKvp("ui:")
local key = FindKvp(h)
while key do print(key); key = FindKvp(h) end
EndFindKvp(h)
```

See also: StartFindKvp, EndFindKvp
