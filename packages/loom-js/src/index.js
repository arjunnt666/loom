function isDead(job) {
  return job && job.status === "dead";
}
module.exports = { isDead, version: "0.1.0" };
