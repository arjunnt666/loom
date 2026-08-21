# loom

background jobs without inventing a second product.

you already know the story. request path gets slow. someone adds a `jobs` table. someone adds `attempts`. then a worker dies mid-send and you learn about leases the hard way.

loom is a small shape for enqueue, claim with a lease, ack, fail with backoff, and priority. you write the handlers. loom owns the queue loop.

not a workflow engine. not a message bus. not kafka with homework.

## works today

- in-memory queue (fine for demos and tests)
- priority claim (critical before low)
- fail -> backoff -> requeue, or dead after max attempts
- expired lease reclaim (a second worker can pick up the job without bumping attempts)
- worker poll loop
- `loom demo` shows ok jobs and a flaky retry

## does not work yet

- durable backend
- reclaim of expired leases across processes
- cron-style recurring schedules

## try it

```bash
cargo test --workspace
cargo build -p loom-cli
./target/debug/loom demo
```

## crates

loom-core, loom-retry, loom-queue, loom-worker, loom-cli

## license

mit. ack your work. do not run payroll on the memory queue.
