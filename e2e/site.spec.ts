import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const SITE = "https://maxleriche.net";

/** Every public page, as the sitemap lists it (paths, not absolute URLs). */
async function sitemapPaths(page: Page): Promise<string[]> {
  const res = await page.request.get("/sitemap.xml");
  expect(res.ok()).toBe(true);
  const paths = [...(await res.text()).matchAll(/<loc>([^<]+)<\/loc>/g)].map(
    (m) => new URL(m[1] ?? "/", SITE).pathname,
  );
  expect(paths.length).toBeGreaterThan(0);
  return paths;
}

/** Hydration and runtime errors show up on the console, not in the HTML. */
function collectErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));
  page.on("console", (msg) => {
    if (msg.type() === "error") errors.push(msg.text());
  });
  return errors;
}

test("every sitemap page renders, has SEO tags and passes axe (WCAG 2.1 AA)", async ({
  page,
}) => {
  const paths = await sitemapPaths(page);
  test.setTimeout(paths.length * 20_000); // budget per page: load, hydrate, axe
  for (const path of paths) {
    await test.step(path, async () => {
      const errors = collectErrors(page);
      const res = await page.goto(path);
      expect.soft(res?.status(), path).toBe(200);
      // Soft: one run lists every page that fails, not just the first.
      await page.waitForLoadState("networkidle");

      await expect.soft(page.locator("h1").first(), path).toBeVisible();
      await expect.soft(page, path).toHaveTitle(/\S/);
      await expect.soft(page.locator('meta[name="description"]'), path).toHaveAttribute(
        "content",
        /\S/,
      );
      await expect.soft(page.locator('link[rel="canonical"]'), path).toHaveAttribute(
        "href",
        new RegExp(`^${SITE}`),
      );
      await expect.soft(page.locator('meta[property="og:image"]'), path).toHaveAttribute(
        "content",
        /\S/,
      );

      const axe = await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
        .analyze();
      expect.soft(
        axe.violations.map((v) => `${v.id}: ${v.help} → ${v.nodes.map((n) => n.html).join(" | ")}`),
        path,
      ).toEqual([]);
      expect.soft(errors, path).toEqual([]);
      page.removeAllListeners("console");
      page.removeAllListeners("pageerror");
    });
  }
});

test("an unknown page answers 404 with the not-found page", async ({ page }) => {
  const res = await page.goto("/this-page-does-not-exist");
  expect(res?.status()).toBe(404);
  await expect(page.locator("h1").first()).toBeVisible();
});

test("the language toggle switches <html lang> and the UI", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("lang", "fr");
  await page.waitForLoadState("networkidle"); // hydrated: the button has its handler
  // Desktop shows the toggle in the bar; mobile has it inside the menu.
  const menu = page.getByRole("button", { name: "Menu" });
  if (await menu.isVisible()) await menu.click();
  await page.getByRole("button", { name: /Switch to English/ }).filter({ visible: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
});

test("feeds and robots are served with the right types", async ({ request }) => {
  for (const [path, type] of [
    ["/rss.xml", "application/rss+xml"],
    ["/sitemap.xml", "xml"],
    ["/robots.txt", "text/plain"],
  ] as const) {
    const res = await request.get(path);
    expect(res.status(), path).toBe(200);
    expect(res.headers()["content-type"], path).toContain(type);
  }
});

test("security headers are set", async ({ request }) => {
  const headers = (await request.get("/")).headers();
  expect(headers["content-security-policy"]).toBeTruthy();
  expect(headers["x-content-type-options"]).toBe("nosniff");
  expect(headers["strict-transport-security"]).toContain("max-age=");
});
