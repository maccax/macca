---
name: Macca.Trace
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.Trace

Converts the value to text and writes it to the resource console.

```lua
Macca.Trace(message: any): void
```

## Parameters

- `message` (any): Value converted to text with tostring.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
Macca.Trace("ready")
```

See also: CreateThread
