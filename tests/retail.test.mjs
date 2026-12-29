import test from "node:test";
import assert from "node:assert/strict";
import { checkCart, tender } from "../src/lib/utils/cart.ts";
import { home, canUse } from "../src/lib/navigation/app-nav.ts";

test("同一商品按箱和散件共同占用基础库存", () => {
	const pack = { product_id: 7, name: "可乐", stock: 50, factor: "24" };
	const basket = [
		{ item: pack, quantity: 2 },
		{ item: { ...pack, factor: "1" }, quantity: 2 },
	];
	assert.equal(checkCart(basket), "");
	basket[1].quantity++;
	assert.match(checkCart(basket), /库存不足/);
	assert.match(checkCart([{ item: { ...pack, factor: "0.5" }, quantity: 1 }]), /整数/);
	assert.equal(checkCart([{ item: { ...pack, factor: "0.5" }, quantity: 2 }]), "");
});
test("现金金额支持小数点和逗号，拒绝精度丢失", () => {
	for (const value of ["", "NaN", "-1", "1.234", "1e4", "3,2.1"]) assert.equal(tender(value), null);
	assert.equal(tender("200,01").minus("159.00").toFixed(2), "41.01");
	assert.equal(tender("3.50").toFixed(2), "3.50");
});
test("收银、整单退货、打印权限互相独立", () => {
	const grants = ["sales:read", "sales:create", "pricing:calculate", "products:read"];
	assert.equal(home(grants), "/app/pos");
	assert.equal(home(["sales:read"]), "/app/dashboard");
	assert.equal(canUse("sales:print", grants), false);
	assert.equal(canUse("sales:refund", grants), false);
	assert.equal(canUse("sales:print", ["sales:*"]), true);
});
