---
name: SetCreateRandomCops
kind: native
category: POLICE
status: stable
confidence: probable
---

# SetCreateRandomCops

Controls spawning of ambient police and their population points.

```lua
SetCreateRandomCops(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetCreateRandomCops(true)
```

See also: EnableDispatchLaw2
