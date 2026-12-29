import test from "node:test";
import assert from "node:assert/strict";
import {
	destination,
	hasPermission,
	canUse,
	appNavItems,
	navItem,
} from "../src/lib/navigation/app-nav.ts";

test("资源通配符只授权当前资源，用户管理仅限管理员", () => {
	assert.ok(hasPermission("products:read", ["products:*"]));
	assert.equal(hasPermission("products:read", ["product:*"]), false);
	assert.equal(hasPermission("*", ["users:*"]), false);
	assert.equal(destination("/app/users", ["users:*"]), "/app/dashboard");
	for (const item of appNavItems) {
		assert.equal(navItem(item.href), item);
		assert.equal(destination(item.href, ["*"]), item.href);
	}
});
test("登录跳转保留授权页面的表格查询，拒绝外部地址与未授权路由", () => {
	const target = "/app/products?q=茶#detail";
	assert.equal(destination(target, ["products:read"]), "/app/products?q=%E8%8C%B6#detail");
	for (const unsafe of [
		"//example.com",
		"https://example.com",
		"/app/users",
		"/app/products-extra",
		"/app/products/../users",
		null,
	]) {
		assert.equal(destination(unsafe, ["products:read"]), "/app/dashboard");
	}
});
test("执行跨模块操作需要显式授权", () => {
	assert.equal(canUse("orders:create", ["orders:*", "products:read"]), false);
	assert.equal(canUse("orders:create", ["orders:*", "products:read", "pricing:calculate"]), true);
	assert.equal(canUse("quick_query:read", ["quick_query:read", "products:*"]), false);
});
