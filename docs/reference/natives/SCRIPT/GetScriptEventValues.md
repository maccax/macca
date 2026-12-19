---
name: GetScriptEventValues
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetScriptEventValues

Resolves an event record by key and updates the supplied value container from its data.

```lua
GetScriptEventValues(eventKey: Hash, values: int64): int64
```

## Parameters

- `eventKey` (Hash): Identifier of the event to resolve. 32-bit identifier for the lookup.
- `values` (int64): Initialized managed array reference that may be replaced.

## Returns

- `values` (int64): values

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local values = GetScriptEventValues(eventKey, 0)
print(values)
```
