// async1 · async fn and .await
//
// 🟦 C#    async Task<int> FetchPriceAsync(string item) { await Task.Delay(10); ... }
//          var price = await FetchPriceAsync("coffee");
// 🦀 Rust  async fn fetch_price(item: &str) -> u32 { sleep(...).await; ... }
//          let price = fetch_price("coffee").await;          // .await goes AFTER the call
//
// The syntax is familiar, but there's one big difference:
//   a C# Task starts running the moment you call the method ("hot"),
//   a Rust Future does NOTHING until something awaits it ("cold"): calling an
//   async fn only builds a description of the work.
// And Rust has no built-in async runtime: a crate provides it. This chapter uses
// tokio, the most common one. #[tokio::main] and #[tokio::test] start it for you.
//
// Need an async result in ordinary, non-async code? Like C#'s
// .GetAwaiter().GetResult(), you can block on it with a runtime:
//     tokio::runtime::Runtime::new().unwrap().block_on(some_future)
//
// (This chapter's first build downloads tokio: give it a minute.)
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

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
        total += fetch_price(item);
    }
    total
}

/// The same total, for code that isn't async itself.
pub fn order_total_blocking(items: &[&str]) -> u32 {
    order_total(items)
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
