---
name: WasEventCanceled
kind: function
category: EVENT
status: stable
confidence: verified
---

# WasEventCanceled

Reads the event cancellation flag.

```lua
WasEventCanceled(): boolean
```

## Returns

true if marked cancelled.

## Notes

Client and server.

## Example

```lua
TriggerEvent("example:deny")
print(WasEventCanceled())
```

See also: CancelEvent
