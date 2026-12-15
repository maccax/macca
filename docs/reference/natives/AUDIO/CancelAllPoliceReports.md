---
name: CancelAllPoliceReports
kind: native
category: AUDIO
status: stable
confidence: strong
---

# CancelAllPoliceReports

Cancels pending police radio reports.

```lua
CancelAllPoliceReports(): void
```

## Returns

No direct return value.

## Notes

Client only. Call it every tick to silence the police radio and the "Crime reported" message: a report already queued is cancelled before it is heard. macca-world does it when world_policeReports is 0 (or follows a ceiling of 0). Checked in game on 15/12/2026.

## Example

```lua
CreateThread(function()
    while true do
        CancelAllPoliceReports()
        Wait(0)
    end
end)
```
