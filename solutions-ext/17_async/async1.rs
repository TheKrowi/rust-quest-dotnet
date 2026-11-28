// async1 · async fn and .await (reference solution)

use std::time::Duration;
use tokio::time::sleep;

/// Pretends to ask a price service.
async fn fetch_price(item: &str) -> u32 {
    sleep(Duration::from_millis(10)).await;
    match item {
        "coffee" => 300,
        "tea" => 250,
        "cake" => 450,
        _ => 0,
    }
}

pub async fn order_total(items: &[&str]) -> u32 {
    let mut total = 0;
    for item in items {
        total += fetch_price(item).await;
    }
    total
}

/// The same total, for code that isn't async itself.
pub fn order_total_blocking(items: &[&str]) -> u32 {
    tokio::runtime::Runtime::new()
        .expect("could not start the tokio runtime")
        .block_on(order_total(items))
}

#[tokio::main]
async fn main() {
    println!("{} cents", order_total(&["coffee", "cake"]).await);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn totals_an_order() {
        assert_eq!(order_total(&["coffee", "cake"]).await, 750);
        assert_eq!(order_total(&[]).await, 0);
    }

    #[test]
    fn works_from_ordinary_code() {
        assert_eq!(order_total_blocking(&["tea", "tea"]), 500);
    }
}
