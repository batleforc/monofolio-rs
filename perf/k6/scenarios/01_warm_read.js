/**
 * Scenario 01: warm read of the SSR pages and the API payloads.
 *
 * Ramp 10 → 50 → 100 VU → 0. Content is in memory, so this measures the SSR
 * render and JSON serialisation hot path.
 *
 * Run: `task perf:run:read` (thresholds enforced) against a running server.
 */
import http from "k6/http";
import { check } from "k6";
import { API, BASE_URL, PAGES } from "../config.js";

export const options = {
  stages: [
    { duration: "20s", target: 10 }, // warm up
    { duration: "40s", target: 50 },
    { duration: "40s", target: 100 },
    { duration: "20s", target: 0 }, // cool down
  ],
  thresholds: {
    // Error rate below 1 %: hard requirement.
    http_req_failed: ["rate<0.01"],
    "http_req_duration{kind:page}": ["p(95)<500", "p(99)<1500"],
    "http_req_duration{kind:api}": ["p(95)<200", "p(99)<800"],
  },
};

function get(path, kind) {
  const res = http.get(`${BASE_URL}${path}`, { tags: { kind } });
  check(res, {
    "status 200": (r) => r.status === 200,
    "body non-empty": (r) => r.body.length > 0,
  });
}

export default function warm_read() {
  for (const path of PAGES) get(path, "page");
  for (const path of API) get(path, "api");
}
