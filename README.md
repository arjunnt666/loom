# loom

durable background jobs.

retries. delays. priorities. workers.
not a workflow engine. not a message bus. not kafka with homework.

you have a thing that should happen later, maybe fail, and try again without you staring at a cron tab.
loom is a small shape for that.

## why

every app grows a `TODO: move this off the request path` comment.
then someone adds a table called `jobs`.
then someone adds a column called `attempts`.
then production pages at 3am because the worker died mid-send.

loom is the boring version of that table and worker loop:
- enqueue a job with a type and payload
- claim work with a lease
- retry with backoff when it blows up
- delay until a time you actually meant
- prefer important work without inventing a second queue product

you still write the handlers.
loom owns the queue shape.

## status

early skeleton.
in memory queue works for demos and tests.
durable backends are sketched, not finished.

do not run payroll on this yet.
do run the demo if you want to see claim / fail / retry in one process.

## crates

- loom-core job types, errors, ids
- loom-retry backoff policies
- loom-queue enqueue, claim, ack, fail
- loom-worker poll loop
- loom-cli local demos

## quick start

```bash
cargo build -p loom-cli
./target/debug/loom version
./target/debug/loom demo
```

## license

mit. schedule carefully. ack your work.
