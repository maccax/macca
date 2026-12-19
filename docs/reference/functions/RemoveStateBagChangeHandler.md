---
name: RemoveStateBagChangeHandler
kind: function
category: EVENT
status: stable
confidence: verified
---

# RemoveStateBagChangeHandler

Stops watching a state.

```lua
RemoveStateBagChangeHandler(cookie: integer): void
```

## Parameters

- `cookie` (integer): The number given by AddStateBagChangeHandler.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
local cookie = AddStateBagChangeHandler('job', 'player:', print)
RemoveStateBagChangeHandler(cookie)
```

See also: AddStateBagChangeHandler
