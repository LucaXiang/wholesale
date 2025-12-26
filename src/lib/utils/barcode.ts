
/**
 * EAN-13 条码工具函数
 */

/**
 * 计算 EAN-13 校验位
 * 算法规则：
 * 1. 从左至右，将前 12 位数字分别乘以 1 或 3（奇数位乘 1，偶数位乘 3）
 * 2. 将乘积相加
 * 3. 用 10 减去（和模 10）的结果，如果结果是 10 则为 0
 */
export function calculateEAN13Checksum(code: string): number {
    if (code.length !== 12) {
        throw new Error("Input must be 12 digits for EAN-13 checksum calculation");
    }

    let sum = 0;
    for (let i = 0; i < 12; i++) {
        const digit = parseInt(code[i]);
        // EAN-13 权重：第1位权重1，第2位权重3... (索引0是第1位)
        const weight = (i % 2 === 0) ? 1 : 3;
        sum += digit * weight;
    }

    const remainder = sum % 10;
    return (10 - remainder) % 10;
}

/**
 * 生成符合 EAN-13 标准的随机条码
 * @param prefix 前缀（可选，默认为 '2' 开头的店内码，通常 20-29 开头用于店内流通）
 */
export function generateEAN13(prefix: string = "20"): string {
    // 确保前缀是数字
    if (!/^\d+$/.test(prefix)) {
        throw new Error("Prefix must be numeric");
    }
    
    // EAN-13 总长 13 位，最后一位是校验位
    // 我们需要生成前 12 位
    let body = prefix;
    const remainingLength = 12 - prefix.length;
    
    if (remainingLength < 0) {
         // 如果前缀太长，截断
         body = prefix.substring(0, 12);
    } else {
        // 补充随机数字
        for (let i = 0; i < remainingLength; i++) {
            body += Math.floor(Math.random() * 10).toString();
        }
    }
    
    const checksum = calculateEAN13Checksum(body);
    return body + checksum;
}
