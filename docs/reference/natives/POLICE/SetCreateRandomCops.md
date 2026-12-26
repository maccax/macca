---
name: SetCreateRandomCops
kind: native
category: POLICE
status: stable
confidence: strong
---

# SetCreateRandomCops

Allows or stops the police officers that the game creates by itself, and the points where it puts them.

```lua
SetCreateRandomCops(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): true lets police officers appear in the streets, false does not.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetCreateRandomCops(true)
```

See also: EnableDispatchLaw2
