---
name: RemoveAllShockingEvents
kind: native
category: EVENT
status: stable
confidence: strong
---

# RemoveAllShockingEvents

Removes shocking events eligible under the ownership option.

```lua
RemoveAllShockingEvents(restrictOwner: boolean = false): void
```

## Parameters

- `restrictOwner` (boolean): True also checks the entry's ownership before removal.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAllShockingEvents()
```
