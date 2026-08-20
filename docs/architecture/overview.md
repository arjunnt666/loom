# Architecture

loom is a small job queue shape:

1. core job types and statuses
2. retry backoff policy
3. queue enqueue / claim / ack / fail
4. worker poll loop
5. cli demos

claim takes a lease. fail either requeues with delay or marks dead after max attempts.
