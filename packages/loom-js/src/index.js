// Helpers for serialized loom jobs (the Job struct as JSON).

const isDead = (job) => !!job && job.status === "dead";

// Dead-lettered jobs first, then by attempts descending.
function triage(jobs) {
  return [...jobs].sort(
    (a, b) => Number(isDead(b)) - Number(isDead(a)) || (b.attempts || 0) - (a.attempts || 0)
  );
}

module.exports = { isDead, triage, version: "0.1.0" };
