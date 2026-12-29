// Writes one sale and its reversal. Run only on a disposable, freshly seeded test database.
import { chromium } from "playwright-core";
import assert from "node:assert/strict";
assert.ok(process.env.RETAIL_TEST_URL, "请显式指定临时演示库的 RETAIL_TEST_URL");
const { origin, hostname } = new URL(process.env.RETAIL_TEST_URL);
assert.ok(["localhost", "127.0.0.1"].includes(hostname));
const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
	const page = await browser.newPage({ baseURL: origin, reducedMotion: "reduce" });
	const errors = [];
	page.on("pageerror", (error) => errors.push(error.message));
	const button = (name) => page.getByRole("button", { name, exact: true }).last();
	const scan = async (code) => {
		await page.keyboard.press("F2");
		await page.keyboard.type(code);
		await page.keyboard.press("Enter");
	};
	await page.goto("/login");
	await page.fill("#username", "admin");
	await page.fill("#password", "admin123");
	await button("登录").click();
	await page.waitForURL("**/app/pos");
	await page.locator(".tile").first().waitFor();
	await scan("6900000000012");
	await scan("6900000000012");
	await scan("6900000000003");
	await page
		.locator(".basket-foot")
		.getByText(/159,00\s*€/)
		.waitFor();
	await button("挂单").click();
	await page.getByText("等待添加商品").waitFor();
	const take = () => page.getByRole("link", { name: "取单", exact: true }).first().click();
	await take();
	await page.waitForURL("**/app/orders");
	await take();
	await page
		.locator(".basket-foot")
		.getByText(/159,00\s*€/)
		.waitFor();
	await page.keyboard.press("F9");
	await page.getByLabel("实收现金 (€)").fill("200,00");
	await page
		.getByRole("dialog")
		.getByText(/41,00\s*€/)
		.waitFor();
	// Losing the first response after commit must not create another sale, even across a reload.
	let id;
	await page.route(
		"**/api/sales",
		async (route) => {
			const response = await route.fetch();
			assert.equal(response.status(), 200);
			id = (await response.json()).id;
			await route.abort("connectionreset");
		},
		{ times: 1 },
	);
	await button("确认已收现金").click();
	await button("按原单号重试").waitFor();
	await page.reload();
	await button("按原单号重试").click();
	await page
		.getByRole("dialog")
		.getByText(new RegExp("单号 #" + id + " "))
		.waitFor();
	await button("下一单").click();
	await page.goto("/app/sales");
	const row = page.locator("details").filter({ hasText: "#" + id + " ·" });
	await row.locator("summary").click();
	await button("整单退货").click();
	await page.getByLabel("退货原因").fill("退回商品");
	await page.getByRole("checkbox").check();
	await button("确认退货入库").click();
	await row.getByText("已退货", { exact: true }).waitFor();
	await page.goto("/app/pos");
	await page.locator(".tile").filter({ hasText: "罐 · 可售 1000" }).first().waitFor();
	assert.deepEqual(errors, []);
	console.log("已验证连续扫码、混合规格、挂单取单、找零、丢失响应后重试、退货回库");
} finally {
	await browser.close();
}
