---
name: database_connections
kind: convar
set_with: set (server only)
default: 4
read_by: server
---

# database_connections

The connections kept open to the database of the server (database_url, in secrets.cfg). 4 carried 25,000 reads a second in our tests: raise it only when the console shows queries that wait. Read at launch.

## Values

1 to 64

## Example

```cfg
set database_connections 4
```
