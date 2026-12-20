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
GetScriptEventValues(eventKey: Hash): table
```

## Parameters

- `eventKey` (Hash): Identifier of the event to resolve. 32-bit identifier for the lookup.

## Returns

- `values` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
for _, value in ipairs(GetScriptEventValues(eventKey)) do print(value) end
```
