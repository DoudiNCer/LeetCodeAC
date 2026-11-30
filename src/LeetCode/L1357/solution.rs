/*
    超市里正在举行打折活动，每隔 n 个顾客会得到 discount 的折扣。

    超市里有一些商品，第 i 种商品为 products[i] 且每件单品的价格为 prices[i] 。

    结账系统会统计顾客的数目，每隔 n 个顾客结账时，该顾客的账单都会打折，折扣为 discount （也就是如果原本账单为 x ，那么实际金额会变成 x - (discount * x) / 100 ），然后系统会重新开始计数。

    顾客会购买一些商品， product[i] 是顾客购买的第 i 种商品， amount[i] 是对应的购买该种商品的数目。

    请你实现 Cashier 类：

    Cashier(int n, int discount, int[] products, int[] prices) 初始化实例对象，参数分别为打折频率 n ，折扣大小 discount ，超市里的商品列表 products 和它们的价格 prices 。
    double getBill(int[] product, int[] amount) 返回账单的实际金额（如果有打折，请返回打折后的结果）。返回结果与标准答案误差在 10^-5 以内都视为正确结果。

    提示：

    1 <= n <= 10^4
    0 <= discount <= 100
    1 <= products.length <= 200
    1 <= products[i] <= 200
    products 列表中 不会 有重复的元素。
    prices.length == products.length
    1 <= prices[i] <= 1000
    1 <= product.length <= products.length
    product[i] 在 products 出现过。
    amount.length == product.length
    1 <= amount[i] <= 1000
    最多有 1000 次对 getBill 函数的调用。
    返回结果与标准答案误差在 10^-5 以内都视为正确结果。
*/

struct Cashier {
    n: i32,
    discount: i32,
    price_map: Vec<i32>,
    cnt: i32,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut cashier = Cashier {
            n,
            discount,
            price_map: vec![0; 201],
            cnt: 0,
        };
        for (i, product) in products.iter().enumerate() {
            cashier.price_map[*product as usize] = prices[i];
        }
        cashier
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut bill = 0f64;
        for (i, p) in product.iter().enumerate() {
            bill += (amount[i] * self.price_map[*p as usize]) as f64;
        }
        self.cnt += 1;
        if self.cnt % self.n == 0 {
            bill *= 100f64 - self.discount as f64;
            bill /= 100f64;
        }
        bill
    }
}

/**
 * Your Cashier object will be instantiated and called as such:
 * let obj = Cashier::new(n, discount, products, prices);
 * let ret_1: f64 = obj.get_bill(product, amount);
 */

#[cfg(test)]
mod tests {
    use crate::LeetCode::L1357::solution::Cashier;

    #[test]
    fn case1() {
        let mut cashier = Cashier::new(
            3,
            50,
            vec![1, 2, 3, 4, 5, 6, 7],
            vec![100, 200, 300, 400, 300, 200, 100],
        );
        let mut bill = cashier.get_bill(vec![1, 2], vec![1, 2]);
        assert_eq!(bill, 500f64);
        bill = cashier.get_bill(vec![3, 7], vec![10, 10]);
        assert_eq!(bill, 4000f64);
        bill = cashier.get_bill(vec![1, 2, 3, 4, 5, 6, 7], vec![1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(bill, 800f64);
        bill = cashier.get_bill(vec![4], vec![10]);
        assert_eq!(bill, 4000f64);
        bill = cashier.get_bill(vec![7, 3], vec![10, 10]);
        assert_eq!(bill, 4000f64);
        bill = cashier.get_bill(vec![7, 5, 3, 1, 6, 4, 2], vec![10, 10, 10, 9, 9, 9, 7]);
        assert_eq!(bill, 7350f64);
        bill = cashier.get_bill(vec![2, 3, 5], vec![5, 3, 2]);
        assert_eq!(bill, 2500f64);
    }
}
