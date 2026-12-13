---
name: ExecuteCommand
kind: function
category: COMMAND
status: stable
confidence: verified
---

# ExecuteCommand

Runs a command line through the command dispatcher.

```lua
ExecuteCommand(commandLine: string): void
```

## Parameters

- `commandLine` (string): Command name followed by its arguments as a single string.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
RegisterCommand("showtime", function() print(GetGameTimer()) end, false)
ExecuteCommand("showtime")
```

See also: RegisterCommand, RegisterKeyMapping
