// async2 · Running futures at the same time (reference solution)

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
    // Start every fetch first (like Task.Run), then wait for each in order.
    let handles: Vec<_> = ids.iter().map(|&id| tokio::spawn(fetch_user(id))).collect();
    let mut users = Vec::new();
    for handle in handles {
        users.push(handle.await.expect("a fetch task panicked"));
    }
    users
}

/// The profile and the settings, fetched at the same time.
pub async fn load_dashboard(id: u32) -> (String, String) {
    tokio::join!(fetch_profile(id), fetch_settings(id))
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
