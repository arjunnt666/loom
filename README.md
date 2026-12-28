loom

you already know this story. request path gets slow. someone adds a jobs table. someone adds attempts. then a worker dies mid send and you learn about leases the hard way.

I wanted a small shape for enqueue, claim with a lease, ack, fail with backoff, and priority. you write the handlers. loom owns the queue loop.

in memory queue is what exists (fine for demos and tests). critical is claimed before low. fail goes to backoff then requeue, or dead after max attempts. if a lease expires a second worker can pick the job up without bumping attempts. `stats()` counts pending, running, succeeded, and dead. `loom demo` shows ok jobs and a flaky retry.

I still owe a durable backend, reclaim of expired leases across processes, and cron style recurring schedules. I am not turning this into a workflow engine or a message bus.

crates: loom-core, loom-retry, loom-queue, loom-worker, loom-cli

```bash
cargo test --workspace
cargo build -p loom-cli
./target/debug/loom demo
```

MIT. ack your work. do not run payroll on the memory queue.
