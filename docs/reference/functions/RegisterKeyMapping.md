---
name: RegisterKeyMapping
kind: function
category: PAD
status: stable
confidence: verified
---

# RegisterKeyMapping

Binds a keyboard key to a command. A plus-prefixed command also has a release counterpart with a minus prefix.

```lua
RegisterKeyMapping(commandName: string, description: string, device: string, keyName: string): void
```

## Parameters

- `commandName` (string): Command name as one word.
- `description` (string): Human-readable binding description, accepted for compatibility.
- `device` (string): Input device name. Only "keyboard" is supported.
- `keyName` (string): Default keyboard key name, e.g. "F6".

## Returns

No return value.

## Notes

Client only.

## Example

```lua
RegisterCommand("showclock", function() print(GetClockHours()) end, false)
RegisterKeyMapping("showclock", "Clock", "keyboard", "F6")
```

See also: RegisterCommand, ExecuteCommand
