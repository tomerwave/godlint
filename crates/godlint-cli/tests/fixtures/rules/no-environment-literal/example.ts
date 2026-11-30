const hosts = {
  staging: "api.staging.example.com",
  production: 'https://api.example.com/production/v1',
};
const stack = `monada-Production`;
const isLive = process.env.NODE_ENV === "production";
const queue = "jobs:staging";
const bucket = "uploads_staging";
// "staging" in a comment is not reported
const notice = "not for production use";
const unrelated = "preproduction";
