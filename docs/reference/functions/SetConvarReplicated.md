---
name: SetConvarReplicated
kind: function
category: CONVAR
status: stable
confidence: verified
---

# SetConvarReplicated

Sets a convar of the server and sends it to every player, now and when they join.

```lua
SetConvarReplicated(convarName: string, value: string): void
```

## Parameters

- `convarName` (string): Its name.
- `value` (string): Its value.

## Returns

No return value.

## Notes

Server only. The name and the value hold 16,384 bytes each at most: beyond that it is an error, and nothing changes. A setr that is too long in a .cfg file stays on the server, and the console names it.

## Example

```lua
SetConvarReplicated("example_visible", "true")
```

See also: GetConvar, SetConvar
