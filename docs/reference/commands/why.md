---
name: why
kind: command
where: server console
permission: command.why
---

# why

Finds what weighs in a resource: for 10 seconds by default and 60 at most, it notes everything this resource does and sends, then lists the lines of script, the events and the commands that took the time, and the events and states that went to the players, the heaviest first. The Resources page of the web console does the same with a button.

```text
why <resource> [seconds]
```

## Example

```text
why garage
```
