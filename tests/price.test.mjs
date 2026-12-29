import test from "node:test";
import assert from "node:assert/strict";
import { lineAmount } from "../src/lib/utils/decimal.ts";
import { formatCurrency } from "../src/lib/utils.ts";

test("按服务端的半偶规则先核单价再计整单金额", () => {
	assert.equal(lineAmount("1.005", 3).toFixed(2), "3.00");
	assert.equal(lineAmount("1.015", 3).toFixed(2), "3.06");
	assert.equal(lineAmount("2.675", 3).toFixed(2), "8.04");
	assert.throws(() => lineAmount("1.00", 2.5), RangeError);
	assert.throws(() => lineAmount("1.00", 0), RangeError);
});
test("大额报价在显示和累加时仍然保留分", () => {
	const amount = lineAmount("99999999.99", 1000000000).plus("0.01").toFixed(2);
	assert.equal(amount, "99999999990000000.01");
	assert.equal(formatCurrency(amount).replace(/\s/g, " "), "99.999.999.990.000.000,01 €");
});
