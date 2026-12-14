import type { Page } from "@playwright/test";
import { expect, test } from "./home";

const PLUGIN_MEMORY_MIB = 24;

test.afterEach(async ({ home }, about) => {
  if (about.status !== about.expectedStatus) {
    await about.attach("portal.log", { body: home.portalLog() });
  }
});

async function addWidget(page: Page, offer: string, room: string) {
  await page.getByRole("button", { name: "Add widget", exact: true }).first().click();
  await page.locator(".offers").getByText(offer, { exact: true }).click();
  const sheet = page.getByRole("dialog");
  await sheet.locator("select").first().selectOption({ label: room });
  await sheet.getByRole("button", { name: "Add", exact: true }).click();
  await expect(sheet).toHaveCount(0);
}

test("from an empty home to the router on the dashboard", async ({ page, home }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  const plugin = page.frameLocator("iframe");

  await test.step("the first person makes an account", async () => {
    await page.goto(home.address);
    await page.locator("input[name=username]").fill("Ala");
    await page.locator("input[type=password]").fill("correct horse battery");
    await page.locator("button[type=submit]").click();
    await page.getByRole("complementary", { name: "Safety" }).getByRole("button").last().click();
  });

  await test.step("the plugin is installed from a file", async () => {
    await page.goto(`${home.address}/settings/plugins`);
    await page.locator("input[type=file]").first().setInputFiles(home.package);
    await page.getByRole("button", { name: "Install", exact: true }).click();
    await expect(page.getByText("Running").first()).toBeVisible();
  });

  await test.step("a router is added by its address", async () => {
    await page.goto(`${home.address}/open/open-mikrotik`);
    const address = plugin.getByRole("textbox", { name: "Address of the router" });
    await address.fill("8.8.8.8", { timeout: 30_000 });
    await plugin.getByRole("button", { name: "Connect" }).click();
    await expect(plugin.getByRole("alert")).toContainText("not an address in a home network");
    await address.fill(home.router);
    await plugin.getByRole("button", { name: "Connect" }).click();
    await expect(plugin.getByRole("heading", { name: "Router", exact: true })).toBeVisible();
    await expect(plugin.locator(".large-tile")).toContainText("Mb/s");
    await expect(plugin.locator(".ports")).toContainText("Port 5");
  });

  await test.step("the router gets another name and shows a year", async () => {
    await plugin.getByRole("button", { name: "Rename" }).click();
    await plugin.getByRole("textbox", { name: "Name" }).fill("Attic");
    await plugin.getByRole("button", { name: "Save" }).click();
    await expect(plugin.getByRole("heading", { name: "Attic" })).toBeVisible();
    await plugin.getByRole("button", { name: "Year", exact: true }).click();
    await expect(plugin.locator(".large-tile .cells")).toContainText("TB");
  });

  await test.step("the widgets of the router are on the dashboard", async () => {
    await page.getByRole("link", { name: "Open Home" }).click();
    await page.getByRole("button", { name: "New dashboard" }).click();
    await page.getByRole("dialog").getByLabel("Name").fill("Network");
    await page.getByRole("button", { name: "Create" }).click();
    const offers = [
      ["Download", "Mb/s"],
      ["Router", "Works"],
      ["Data of 24 hours", "GB downloaded"],
      ["Last 24 hours", "peak 42"],
      ["Ports", "Traffic on 2 of 5"],
    ] as const;
    for (const [offer] of offers) {
      await addWidget(page, offer, "Attic");
    }
    await page.getByRole("button", { name: "Done" }).click();
    const faces = page.locator(".board > .widget");
    await expect(faces).toHaveCount(offers.length);
    for (const [index, [, shown]] of offers.entries()) {
      await expect(faces.nth(index).frameLocator("iframe").locator(".face")).toContainText(shown);
    }
    await page.screenshot({ path: test.info().outputPath("dashboard.png") });
  });

  await test.step("everything is still there after a restart", async () => {
    await home.restartPortal();
    await expect(async () => {
      await page.goto(`${home.address}/open/open-mikrotik`);
      await expect(plugin.getByRole("heading", { name: "Attic" })).toBeVisible({ timeout: 5_000 });
    }).toPass({ timeout: 60_000 });
    await expect(plugin.locator(".large-tile")).toContainText("Mb/s");
  });

  await test.step("nothing broke on the way, and little memory is held", async () => {
    expect(errors).toEqual([]);
    const memory = home.memoryOf("bin/open-mikrotik-plugin");
    console.log(`the plugin holds ${memory.toFixed(1)} MiB`);
    expect(memory).toBeLessThan(PLUGIN_MEMORY_MIB);
  });
});
