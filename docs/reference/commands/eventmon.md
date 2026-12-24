---
name: eventmon
kind: command
where: server console, F8
permission: command.eventmon
---

# eventmon

Opens a live panel in the game: the events your scripts receive from the server and send to it, and the messages they send to their pages, the heaviest first, with how often and how big. eventmon 0 closes it, eventmon alone switches it. The Events button at the top of the F8 console does the same. Closed, it counts nothing. On a server, it needs the right command.eventmon, unless console_playerTools is 1. In the server console, it counts instead what each resource sends to all the players, for 10 seconds by default and 120 at most, then lists the heaviest events and states: times per second, players, KB per second. Nothing is counted the rest of the time, unless metrics_key is set.

```text
eventmon [1 | 0], or eventmon [seconds] in the server console
```

## Example

```text
eventmon 1
```
