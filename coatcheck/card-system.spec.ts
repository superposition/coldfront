import { expect, test, type Page, type TestInfo } from "@playwright/test";

const host = process.env.COATCHECK_URL ?? "http://127.0.0.1:3101";

async function openStory(page: Page, storyId: string) {
  await page.goto(`${host}/__coatcheck/frame/${storyId}`);
  await expect(page.locator("[data-coatcheck-frame]")).toHaveAttribute(
    "data-story-id",
    storyId
  );
  await expect(page.locator("[data-coatcheck-ready]")).toBeAttached();
  await expect(page.locator("[data-coatcheck-error]")).toHaveCount(0);
}

async function capture(page: Page, testInfo: TestInfo, name: string) {
  await page.screenshot({
    path: testInfo.outputPath(`${name}.png`),
    fullPage: true
  });
}

test("manifest advertises stable story frames and card-system cases", async ({
  page,
  request
}, testInfo) => {
  const response = await request.get(`${host}/__coatcheck/manifest.json`);
  expect(response.ok()).toBe(true);
  expect(response.headers()["content-type"]).toContain("application/json");

  const manifest = await response.json();
  expect(manifest.frame).toMatchObject({
    path: "/__coatcheck/frame",
    story_query: "story",
    root_selector: "[data-coatcheck-frame]",
    ready_selector: "[data-coatcheck-ready]",
    error_selector: "[data-coatcheck-error]"
  });

  const ids = manifest.stories.map((story: { id: string }) => story.id);
  expect(ids).toEqual(
    expect.arrayContaining([
      "companion-card",
      "resource-card",
      "route-option",
      "decision-card",
      "companion-card-matrix",
      "resource-card-matrix",
      "route-option-matrix",
      "decision-card-matrix",
      "field-choice-scene"
    ])
  );

  await openStory(page, "field-choice-scene");
  await expect(page.getByTestId("field-choice-scene")).toBeVisible();
  await capture(page, testInfo, "field-choice-scene");
});

test("workbench switches card stories without reloading the page", async ({
  page
}) => {
  await page.goto(host);
  const workbenchUrl = page.url();

  await page.getByRole("button", { name: "Companion card", exact: true }).click();
  await expect(page.getByTestId("companion-card-playground")).toBeVisible();
  expect(page.url()).toBe(workbenchUrl);

  await page.getByRole("button", { name: "Route option", exact: true }).click();
  await expect(page.getByTestId("route-option-playground")).toBeVisible();
  expect(page.url()).toBe(workbenchUrl);
});

test("route choices support pointer and keyboard input while disabled stays inert", async ({
  page
}, testInfo) => {
  await openStory(page, "route-option");

  const selection = page.getByTestId("route-selection");
  const ridge = page.getByTestId("route-ridge");
  const river = page.getByTestId("route-river");
  const tunnel = page.getByTestId("route-tunnel");

  await ridge.click();
  await expect(selection).toHaveAttribute("data-selection", "ridge");
  await expect(ridge).toHaveAttribute("aria-pressed", "true");
  await expect(river).toHaveAttribute("aria-pressed", "false");

  await river.focus();
  await page.keyboard.press("Enter");
  await expect(selection).toHaveAttribute("data-selection", "river");
  await expect(river).toHaveAttribute("aria-pressed", "true");

  await ridge.focus();
  await page.keyboard.press("Space");
  await expect(selection).toHaveAttribute("data-selection", "ridge");
  await expect(ridge).toHaveAttribute("aria-pressed", "true");

  await expect(tunnel).toBeDisabled();
  await tunnel.evaluate((button: HTMLButtonElement) => button.click());
  await expect(selection).toHaveAttribute("data-selection", "ridge");

  await capture(page, testInfo, "route-option-interactions");
});

test("decision choices support pointer and keyboard input while disabled stays inert", async ({
  page
}, testInfo) => {
  await openStory(page, "decision-card");

  const selection = page.getByTestId("decision-selection");
  const share = page.getByTestId("decision-share");
  const save = page.getByTestId("decision-save");
  const flare = page.getByTestId("decision-flare");

  await share.click();
  await expect(selection).toHaveAttribute("data-selection", "share");
  await expect(share).toHaveAttribute("aria-pressed", "true");

  await save.focus();
  await page.keyboard.press("Enter");
  await expect(selection).toHaveAttribute("data-selection", "save");
  await expect(save).toHaveAttribute("aria-pressed", "true");

  await share.focus();
  await page.keyboard.press("Space");
  await expect(selection).toHaveAttribute("data-selection", "share");

  await expect(flare).toBeDisabled();
  await flare.evaluate((button: HTMLButtonElement) => button.click());
  await expect(selection).toHaveAttribute("data-selection", "share");

  await capture(page, testInfo, "decision-card-interactions");
});

test("route and decision interactions remain operable with reduced motion", async ({
  browser
}, testInfo) => {
  const context = await browser.newContext({ reducedMotion: "reduce" });
  const page = await context.newPage();

  expect(
    await page.evaluate(() => matchMedia("(prefers-reduced-motion: reduce)").matches)
  ).toBe(true);

  await openStory(page, "route-option");
  const ridge = page.getByTestId("route-ridge");
  await ridge.click();
  await expect(page.getByTestId("route-selection")).toHaveAttribute(
    "data-selection",
    "ridge"
  );
  await expect(ridge).toHaveCSS("transform", "none");
  expect(
    await ridge.evaluate((element) => getComputedStyle(element).transitionProperty)
  ).not.toContain("transform");

  await openStory(page, "decision-card");
  const save = page.getByTestId("decision-save");
  await save.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("decision-selection")).toHaveAttribute(
    "data-selection",
    "save"
  );
  await expect(save).toHaveCSS("transform", "none");

  await capture(page, testInfo, "reduced-motion-interactions");
  await context.close();
});
