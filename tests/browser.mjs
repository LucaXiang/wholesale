// Run against the local demo fixture. No orders or inventory movements are submitted.
import { chromium } from "playwright-core";
import assert from "node:assert/strict";
const url = new URL(process.env.WHOLESALE_TEST_URL ?? "http://127.0.0.1:4173");
assert.ok(["localhost", "127.0.0.1"].includes(url.hostname), "仅对本机演示服务运行");
const browser = await chromium.launch({ channel: "chrome", headless: true });
const errors = [];
try {
	const page = await browser.newPage({
		baseURL: url.origin,
		viewport: { width: 1366, height: 850 },
		reducedMotion: "reduce",
	});
	page.on("pageerror", (error) => errors.push(error.message));
	page.on("response", (response) => {
		if (response.status() >= 400)
			errors.push([response.status(), new URL(response.url()).pathname]);
	});
	const click = (name) => page.getByRole("button", { name, exact: true }).last().click();
	await page.goto("/login");
	await page.fill("#username", "admin");
	await page.fill("#password", "admin123");
	await click("登录");
	await page.waitForURL("**/app/pos");
	await page.goto("/app/products");
	await page.locator("tbody tr").first().waitFor();
	await page.getByPlaceholder("搜索...").fill("SKU002");
	await page.waitForURL(/q=SKU002/);
	assert.equal(await page.locator("tbody tr").count(), 1);
	await page.setViewportSize({ width: 375, height: 812 });
	await page.emulateMedia({ colorScheme: "dark" });
	await page.locator("details summary").first().click();
	await click("查看详情");
	await page.getByRole("dialog").getByText("SKU002", { exact: true }).first().waitFor();
	assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 375);
	await page.keyboard.press("Escape");
	await page.goto("/app/quick-query");
	await page.getByText("选择商品与规格", { exact: true }).waitFor();
	await page.keyboard.type("6900000000012");
	await page.keyboard.press("Enter");
	await click("指定客户");
	await page.locator("#analysis-target-selector").click();
	await page.getByText("张三便利店", { exact: true }).last().click();
	await page.locator("#calculator-qty").fill("3");
	await page.getByText("核定单价", { exact: true }).waitFor();
	await page
		.getByText(/216,00\s*€/)
		.first()
		.waitFor();
	await page.locator("#calculator-qty").fill("0");
	await page.getByRole("alert").filter({ hasText: "正整数" }).waitFor();
	await page.goto("/app/orders");
	await click("新建草稿");
	await click("添加商品");
	await page.getByText("SKU001", { exact: true }).last().click();
	await page.getByText("箱(24罐)", { exact: true }).last().click();
	await click("确认选择");
	await page.locator('[aria-label$="数量"]').last().fill("3");
	await page.locator('[role="dialog"] button:enabled').filter({ hasText: "保存草稿" }).waitFor();
	await page
		.getByRole("dialog")
		.getByText(/216,00\s*€/)
		.first()
		.waitFor();
	await page.keyboard.press("Escape");
	await page.setViewportSize({ width: 1366, height: 850 });
	await click("退出登录");
	await page.waitForURL(/\/login/);
	assert.deepEqual(errors, []);
	console.log("已验证登录、商品筛选、手机详情、条码识别、指定客户核价、按箱报价和退出登录");
} finally {
	await browser.close();
}
