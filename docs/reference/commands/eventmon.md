---
name: eventmon
kind: command
where: F8
permission: none
---

# eventmon

Opens a live panel in the game: the events your scripts receive from the server and send to it, and the messages they send to their pages, the heaviest first, with how often and how big. eventmon 0 closes it, eventmon alone switches it. The Events button at the top of the F8 console does the same. Closed, it counts nothing.

```text
eventmon [1 | 0]
```

## Example

```text
eventmon 1
```
