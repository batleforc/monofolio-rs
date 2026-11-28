// Base URL of the server under test (`task dev`, the image, or compose).
export const BASE_URL = __ENV.PERF_URL || "http://localhost:3000";

// What a visitor and the hydrated front fetch: SSR pages, then API payloads.
export const PAGES = ["/", "/blog", "/docs", "/projects", "/about"];
export const API = ["/api/v1/home", "/api/v1/nav/blog", "/api/v1/search"];
