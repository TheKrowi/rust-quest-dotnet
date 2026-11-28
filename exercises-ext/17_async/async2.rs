// async2 · Running futures at the same time
//
// 🟦 C#    var users = await Task.WhenAll(ids.Select(id => FetchUserAsync(id)));
//          var (profile, settings) = (await profileTask, await settingsTask);  // both started first
// 🦀 Rust  tokio::join!(a, b)                    // run a fixed number of futures concurrently
//          tokio::spawn(future)                  // like Task.Run: start a task, get a JoinHandle
//          handle.await                          // like awaiting the Task: Ok(value)
//
// Awaiting futures one after another runs them one after another: every fetch
// waits for the previous one. Because Rust futures are lazy, you have to ASK
// for concurrency: join them, or spawn them as tasks first and await the handles
// afterwards.
//
// The tests time your code: fetching 5 users must take about as long as one fetch.
//
// ✅ Make both functions concurrent so the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::time::Duration;
use tokio::time::sleep;

async fn fetch_user(id: u32) -> String {
    sleep(Duration::from_millis(200)).await;
    format!("user-{id}")
}

async fn fetch_profile(id: u32) -> String {
    sleep(Duration::from_millis(200)).await;
    format!("profile of {id}")
}

async fn fetch_settings(id: u32) -> String {
    sleep(Duration::from_millis(200)).await;
    format!("settings of {id}")
}

/// Every user, in the same order as the ids.
pub async fn fetch_all(ids: &[u32]) -> Vec<String> {
    let mut users = Vec::new();
    for &id in ids {
        users.push(fetch_user(id).await);
    }
    users
}

/// The profile and the settings, fetched at the same time.
pub async fn load_dashboard(id: u32) -> (String, String) {
    let profile = fetch_profile(id).await;
    let settings = fetch_settings(id).await;
    (profile, settings)
}

#[tokio::main]
async fn main() {
    println!("{:?}", fetch_all(&[1, 2, 3]).await);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[tokio::test]
    async fn fetches_users_concurrently() {
        let start = Instant::now();
        let users = fetch_all(&[1, 2, 3, 4, 5]).await;
        let took = start.elapsed();
        assert_eq!(users, vec!["user-1", "user-2", "user-3", "user-4", "user-5"]);
        assert!(took < Duration::from_millis(600), "took {took:?}: the fetches ran one after another");
    }

    #[tokio::test]
    async fn loads_the_dashboard_concurrently() {
        let start = Instant::now();
        let (profile, settings) = load_dashboard(7).await;
        let took = start.elapsed();
        assert_eq!(profile, "profile of 7");
        assert_eq!(settings, "settings of 7");
        assert!(took < Duration::from_millis(350), "took {took:?}: profile and settings waited for each other");
    }
}
