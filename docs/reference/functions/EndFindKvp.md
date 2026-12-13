---
name: EndFindKvp
kind: function
category: KVP
status: stable
confidence: verified
---

# EndFindKvp

Releases the key iterator’s resources.

```lua
EndFindKvp(handle: integer): void
```

## Parameters

- `handle` (integer): Key search handle returned by StartFindKvp.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
local h = StartFindKvp("ui:")
EndFindKvp(h)
```

See also: StartFindKvp, FindKvp
