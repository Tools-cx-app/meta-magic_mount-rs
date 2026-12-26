/*
 * Copyright (C) 2026 meta-magic_mount-rs developers
 * SPDX-License-Identifier: GPL-v3
 */

// Modified for Magic Mount. See public/Wear-NOTICE.md for the Apache-2.0 license.

import assert from "node:assert/strict";
import { chromium } from "playwright";
import { createServer } from "vite";

const server = await createServer({
  server: { host: "127.0.0.1", port: 0 },
  logLevel: "error",
});
await server.listen();
const origin = server.resolvedUrls.local[0];
const browser = await chromium.launch({
  executablePath: process.env.CHROME_PATH,
});
const errors = [];
const insetsUrl = "https://mui.kernelsu.org/internal/insets.css";

async function watch(size, scale, locale = "en", prepareApi) {
  const page = await browser.newPage({
    viewport: { width: size, height: size },
    deviceScaleFactor: 2,
    hasTouch: true,
    isMobile: true,
    reducedMotion: "reduce",
  });
  page.setDefaultTimeout(6000);
  page.on("pageerror", (error) => {
    console.error(error.message);
    errors.push(error.message);
  });

  await page.addInitScript(
    ({ scale, locale }) => {
      localStorage.setItem("locale", locale);
      window.ksu = { isRunningInWearOS: () => true };
      window.wearRotaryResets = 0;
      window.wearWebUi = {
        resetRotaryTarget: () => window.wearRotaryResets++,
        getWearOSEnvironmentInfo: () =>
          JSON.stringify({ version: 1, scale, round: true, hourCycle: "h23" }),
        setScaleForWebViewEnable: (enabled) =>
          (window.wearScaleEnabled = enabled),
      };
    },
    { scale, locale },
  );
  const managerRequests = [];
  page.on("request", (request) => managerRequests.push(request.url()));
  await page.route("https://mui.kernelsu.org/**", (r) =>
    r.fulfill({
      contentType: "text/css",
      body: ":root{--primary:#b8e986;--onPrimary:#102008;--background:#000;--onBackground:#fff}",
    }),
  );
  await page.route("https://api.github.com/**", (r) =>
    r.fulfill({
      json: [
        { login: "Test", type: "User", html_url: "https://github.com/Test" },
      ],
    }),
  );
  await page.route(origin + "host", (r) =>
    r.fulfill({
      contentType: "text/html",
      body:
        '<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><style>html,body{margin:0;background:#000;overflow:clip}iframe{border:0;width:' +
        size / scale +
        "px;height:" +
        size / scale +
        "px;transform:scale(" +
        scale +
        ');transform-origin:0 0;border-radius:50%}</style><iframe src="/"></iframe>',
    }),
  );
  if (prepareApi) {
    // Install controlled responses before Vue mounts, without timers or real shell calls.
    await page.route(origin + "src/main.ts", async (route) => {
      const response = await route.fetch();
      const init = `import { MockAPI } from "/src/lib/api.mock.ts"; (${prepareApi})(MockAPI);\n`;
      await route.fulfill({ response, body: init + (await response.text()) });
    });
  }
  await page.goto(origin + "host");
  const frame = page.frames().find((item) => item.parentFrame());
  await frame.locator(".mmrs-wear-hero").first().waitFor();
  await frame.waitForFunction(
    () => !document.querySelector(".mmrs-wear-loading"),
  );
  assert.equal(managerRequests.includes(insetsUrl), false);
  return { page, frame };
}

async function center(locator) {
  await locator.evaluate((element) =>
    element.scrollIntoView({ block: "center" }),
  );
  await locator.page().waitForTimeout(100);
}

async function selectPage(frame, page, index) {
  const pager = frame.locator(".wear-pager");
  await pager.focus();
  await page.keyboard.press("Home");
  // The pager has arrow navigation, so read the active index instead of assuming Home.
  const current = Number(
    await frame
      .locator(".wear-pane[data-active=true]")
      .getAttribute("data-wear-page-index"),
  );
  for (let step = current; step < index; step++)
    await page.keyboard.press("ArrowRight");
  for (let step = current; step > index; step--)
    await page.keyboard.press("ArrowLeft");
  await frame.waitForFunction(
    (index) =>
      document
        .querySelector(`.wear-pane[data-wear-page-index="${index}"]`)
        ?.getAttribute("data-active") === "true",
    index,
  );
  await page.waitForTimeout(250);
}

async function tap(control) {
  await center(control);
  await control.click();
}

async function back(frame) {
  await frame.evaluate(() => history.back());
  await frame.page().waitForTimeout(250);
}
try {
  for (const style of ["md3", "miuix"]) {
    const page = await browser.newPage();
    page.setDefaultTimeout(8000);
    await page.route("https://mui.kernelsu.org/**", (route) => route.abort());
    await page.addInitScript((style) => {
      localStorage.setItem("uiStyle", style);
      if (style === "md3") return;
      window.ksu = { isRunningInWearOS: () => false };
      window.wearWebUi = {
        setScaleForWebViewEnable: () => (window.wearCalled = true),
      };
    }, style);
    await page.goto(origin);
    await page
      .locator(style === "md3" ? ".bottom-nav" : ".app__bottom")
      .waitFor();
    assert.equal(
      await page.locator('head link[href="' + insetsUrl + '"]').count(),
      1,
    );
    assert.equal(await page.locator(".wear-app").count(), 0);
    assert.equal(await page.evaluate(() => window.wearCalled), undefined);
    assert.equal(
      await page.evaluate(async () => {
        const { isRunningInWearOS } = await import("/src/lib/wearLayout.ts");
        window.ksu = { isRunningInWearOS: () => "true" };
        if (isRunningInWearOS()) return false;
        window.ksu.isRunningInWearOS = () => {
          throw new Error("Unavailable");
        };
        return !isRunningInWearOS();
      }),
      true,
    );
    await page.close();
  }
  console.log("PASS phone themes");
  {
    const { page, frame } = await watch(192, 0.6, "zh");
    assert.equal(await frame.evaluate(() => window.wearScaleEnabled), false);
    await frame.getByText("启动快照").waitFor();
    const button = (name) =>
      frame.getByRole("button", { name, exact: typeof name === "string" });
    await tap(button("系统详情"));
    await frame.getByText("Enforcing").waitFor();
    await back(frame);
    await tap(button("重启"));
    await frame.getByRole("alertdialog").waitFor();
    await tap(frame.locator(".wear-alert-dismiss"));
    await frame.getByRole("alertdialog").waitFor({ state: "hidden" });
    console.log("PASS watch system details and reboot cancellation");
    await selectPage(frame, page, 1);
    const source = frame.getByRole("textbox", { name: "挂载源" });
    await source.fill("APatch");
    await source.press("Enter");
    await tap(frame.getByRole("switch"));
    await tap(button(/^额外挂载分区/));
    const input = frame.getByRole("textbox");
    async function add(name) {
      await input.fill(name);
      await tap(button("添加"));
    }
    await add("system");
    await frame.getByText(/^请输入单级分区名/).waitFor();
    await add("my_product");
    await add("my_product");
    await frame.getByText("分区已添加").waitFor();
    const remove = button("移除 my_product");
    assert.equal(await remove.count(), 1);
    await tap(remove);
    await tap(frame.locator(".wear-alert-dismiss"));
    await frame.getByRole("alertdialog").waitFor({ state: "hidden" });
    await tap(remove);
    await tap(frame.locator(".wear-alert-confirm"));
    await remove.waitFor({ state: "detached" });
    await add("my_product");
    await back(frame);
    await button(/^额外挂载分区.*1$/).waitFor();
    await tap(button("额外分区 3"));
    await add("odm");
    await back(frame);
    await button("额外分区 4").waitFor();
    await frame
      .locator(".wear-pane[data-active=true] .wear-list-viewport")
      .evaluate((el) => (el.scrollTop = el.scrollHeight));
    await tap(button("保存配置"));
    await frame
      .locator('.mmrs-wear-toast[aria-label="配置保存成功"]')
      .waitFor();
    await source.fill("Unsaved");
    await source.press("Enter");
    await tap(button("重载配置"));
    await frame.waitForFunction(
      () => document.querySelector(".mmrs-source textarea")?.value === "APatch",
    );
    assert.equal(await frame.getByRole("switch").isChecked(), false);
    await button(/^额外挂载分区.*1$/).waitFor();
    await button("额外分区 4").waitFor();
    console.log("PASS partition validation, removal, config save and reload");
    await selectPage(frame, page, 2);
    await tap(button("搜索模块"));
    await input.fill("ReVanced");
    await input.press("Enter");
    await tap(button(/^YouTube ReVanced/));
    await frame.getByText("system/app/YouTube").waitFor();
    await back(frame);
    await button("ReVanced").waitFor();
    await back(frame);
    await tap(button(/^筛选/));
    await tap(frame.getByRole("radio", { name: "未挂载" }));
    await back(frame);
    await button(/^筛选.*未挂载.*1$/).waitFor();
    await button(/^Sound Enhancer/).waitFor();
    console.log("PASS module search, details, return and filtering");
    await selectPage(frame, page, 3);
    await tap(button("贡献者"));
    await button(/^Test/).waitFor();
    assert.ok(await frame.evaluate(() => window.wearRotaryResets > 0));
    await page.close();
  }
  {
    const { page, frame } = await watch(240, 1);
    await frame.evaluate(() => {
      for (const scale of [0.8, -1])
        window.dispatchEvent(
          new CustomEvent("wear-environment-change", {
            detail: { version: 1, scale, round: false, hourCycle: "h12" },
          }),
        );
    });
    await frame.locator('.wear-frame[data-round="false"]').waitFor();
    assert.match(await frame.locator(".wear-time time").textContent(), /[AP]M/);
    assert.equal(
      await frame
        .locator(".wear-app")
        .evaluate((el) => el.style.getPropertyValue("--wear-unit")),
      "1.25px",
    );
    await page
      .locator("iframe")
      .evaluate((el) => (el.style.borderRadius = "0"));
    await selectPage(frame, page, 1);
    await tap(frame.getByRole("button", { name: /^Language/ }));
    await tap(frame.getByRole("radio", { name: "简体中文" }));
    await frame.getByRole("heading", { name: "配置" }).waitFor();
    await page.close();
    console.log("PASS environment updates and square display");
  }
  {
    const { page, frame } = await watch(225, 1);
    await frame.evaluate(async () => {
      const { MockAPI } = await import("/src/lib/api.mock.ts");
      const { moduleStore } = await import("/src/lib/stores/moduleStore.ts");
      const read = MockAPI.scanModules;
      MockAPI.scanModules = async () => {
        throw new Error("Unavailable");
      };
      await moduleStore.loadModules();
      MockAPI.scanModules = read;
    });
    await frame.locator('.mmrs-wear-hero[data-status="abnormal"]').waitFor();
    assert.equal(
      await frame.locator(".mmrs-metric-card strong").first().textContent(),
      "2",
    );
    await tap(frame.locator(".mmrs-wear-hero"));
    await frame
      .locator('.wear-navigation-entry[data-active="true"] .wear-alert')
      .getByText("Failed to scan modules", { exact: true })
      .waitFor();
    await back(frame);
    await frame
      .locator(".wear-pane[data-active=true] .wear-list-viewport")
      .evaluate((el) => (el.scrollTop = el.scrollHeight));
    await tap(frame.getByRole("button", { name: "Refresh", exact: true }));
    await frame.locator('.mmrs-wear-hero[data-status="working"]').waitFor();
    await page.close();
    console.log("PASS scan failure and retry with previous data");
  }
  {
    const { page, frame } = await watch(225, 1, "en", (api) => {
      const scan = new Promise((resolve) => (window.finishScan = resolve));
      const device = new Promise((resolve) => (window.finishDevice = resolve));
      api.getDeviceStatus = () => device;
      api.scanModules = async () => {
        await scan;
        return Array.from({ length: 500 }, (_, i) => ({
          id: "sample-" + i,
          name: "Sample " + i,
          author: "Tester",
          description: "",
          version: "1.0",
          is_mounted: i % 2 === 0,
          paths:
            i === 0
              ? Object.fromEntries(
                  Array.from({ length: 1000 }, (_, j) => [
                    "system/etc/rule" + j,
                    "replace",
                  ]),
                )
              : {},
        }));
      };
      window.reads = {};
      for (const key of [
        "loadConfig",
        "getDeviceStatus",
        "getVersion",
        "getSystemInfo",
        "scanModules",
      ]) {
        const read = api[key];
        api[key] = () => {
          window.reads[key] = (window.reads[key] ?? 0) + 1;
          return read();
        };
      }
    });

    // Neither the device nor the module scan has returned yet.
    await frame.locator('.mmrs-wear-hero[data-status="loading"]').waitFor();
    await frame.getByText("1.2.0-mock").waitFor();
    const metrics = frame.locator(".mmrs-metric-card strong");
    assert.deepEqual(await metrics.allTextContents(), ["…", "KSU"]);
    await frame.evaluate(() => window.finishScan());
    await frame.locator('.mmrs-wear-hero[data-status="working"]').waitFor();
    assert.deepEqual(await metrics.allTextContents(), ["250", "KSU"]);
    assert.equal(
      await frame.locator(".mmrs-module-card, .mmrs-brand-header").count(),
      0,
    );
    await frame.evaluate(() =>
      window.finishDevice({ model: "Watch", android: "15" }),
    );
    await frame.getByText("Watch", { exact: true }).waitFor();

    await selectPage(frame, page, 1);
    const source = frame.getByRole("textbox", { name: "Mount Source" });
    await source.fill("Unsaved");
    await source.press("Enter");
    await selectPage(frame, page, 0);
    await frame
      .locator(".mmrs-status-screen .wear-list-viewport")
      .evaluate((el) => (el.scrollTop = el.scrollHeight));
    await tap(frame.getByRole("button", { name: "Refresh", exact: true }));
    await frame.waitForFunction(() => window.reads.scanModules === 2);
    assert.deepEqual(await frame.evaluate(() => window.reads), {
      loadConfig: 1,
      getDeviceStatus: 1,
      getVersion: 1,
      scanModules: 2,
    });
    await selectPage(frame, page, 1);
    assert.equal(await source.inputValue(), "Unsaved");
    await selectPage(frame, page, 2);
    const cards = frame.locator(".mmrs-module-card");
    await cards.first().waitFor();
    assert.ok((await cards.count()) < 30);
    await tap(cards.first());
    const details = frame.locator(".mmrs-module-details");
    await details.getByText("system/etc/rule0", { exact: true }).waitFor();
    const visibleRules = details.locator('[data-icon="file"]');
    assert.ok((await visibleRules.count()) < 30);
    const viewport = details.locator(".wear-list-viewport");
    await viewport.evaluate((el) => {
      el.dispatchEvent(
        new CustomEvent("wear-rotary", {
          bubbles: true,
          cancelable: true,
          detail: { delta: el.scrollHeight },
        }),
      );
    });
    await details.getByText("system/etc/rule999", { exact: true }).waitFor();
    assert.ok((await visibleRules.count()) < 30);
    await back(frame);
    await frame.evaluate(() => history.forward());
    await details.getByText("system/etc/rule0", { exact: true }).waitFor();
    await back(frame);
    await tap(cards.nth(1));
    await details.getByRole("heading", { name: "Sample 2" }).waitFor();
    assert.equal(await visibleRules.count(), 0);
    await page.close();
    console.log(
      "PASS incremental status, cached refresh, retained draft, 500 modules and 1000 rules",
    );
  }
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
  await server.close();
}
