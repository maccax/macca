---
name: RegisterCommand
kind: function
category: COMMAND
status: stable
confidence: verified
---

# RegisterCommand

Registers a resource command and its callback.

```lua
RegisterCommand(commandName: string, handler: function, restricted: boolean = false): void
```

## Parameters

- `commandName` (string): Command name as one word.
- `handler` (function): Callback receiving the source, argument list and raw command line.
- `restricted` (boolean): Whether to register a restricted command. Default is false.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
RegisterCommand("clock", function() print(GetGameTimer()) end, false)
```

See also: ExecuteCommand, RegisterKeyMapping
