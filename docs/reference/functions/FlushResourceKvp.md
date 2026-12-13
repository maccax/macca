---
name: FlushResourceKvp
kind: function
category: KVP
status: stable
confidence: verified
---

# FlushResourceKvp

Accepts a flush request. Stored writes already use the same persistence path.

```lua
FlushResourceKvp(): void
```

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
FlushResourceKvp()
```

See also: StartFindKvp
