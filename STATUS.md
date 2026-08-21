# Status

## works today
- in-memory queue enqueue / claim / ack / fail
- priority ordering on claim
- exponential backoff on fail
- worker poll loop
- unit tests for priority and retry
- `loom demo`

## does not work yet
- durable queue backend
- lease reclaim for crashed workers
- recurring schedules

CI fails if the workspace does not compile or tests fail.
