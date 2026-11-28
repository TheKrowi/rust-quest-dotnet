// async3 · 👹 BOSS: The Status Page
//
// 🟦 C#    var timeout = Task.Delay(limit);
//          var winner = await Task.WhenAny(PingAsync(service), timeout);
//          // or: new CancellationTokenSource(limit) passed to every call
// 🦀 Rust  match tokio::time::timeout(limit, ping(&service)).await {
//              Ok(healthy) => ...,     // answered in time
//              Err(_) => ...,          // took longer than `limit`
//          }
//
// A status page checks many services. Build check_all:
//   - check every service AT THE SAME TIME (a slow one mustn't hold up the rest)
//   - give each one at most `limit` to answer:
//       answered true  -> Status::Up
//       answered false -> Status::Down
//       too slow       -> Status::Timeout
//   - return (name, status) in the SAME ORDER as the input
//
// Tip: tokio::spawn needs a future that owns everything it uses (a 'static
// future), so move each Service into its task: tokio::spawn(async move { ... }).
//
// ✅ Replace the todo!() and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::time::Duration;
use tokio::time::{sleep, timeout};

#[derive(Debug, Clone)]
pub struct Service {
    pub name: String,
    pub latency_ms: u64,
    pub healthy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    Up,
    Down,
    Timeout,
}

/// Pretends to call the service's health endpoint.
async fn ping(service: &Service) -> bool {
    sleep(Duration::from_millis(service.latency_ms)).await;
    service.healthy
}

pub async fn check_all(services: Vec<Service>, limit: Duration) -> Vec<(String, Status)> {
    todo!()
}

#[tokio::main]
async fn main() {
    let services = vec![
        Service { name: "api".into(), latency_ms: 30, healthy: true },
        Service { name: "search".into(), latency_ms: 900, healthy: true },
    ];
    for (name, status) in check_all(services, Duration::from_millis(200)).await {
        println!("{name:<8} {status:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn service(name: &str, latency_ms: u64, healthy: bool) -> Service {
        Service { name: name.to_string(), latency_ms, healthy }
    }

    #[tokio::test]
    async fn reports_every_status_in_order() {
        let services = vec![
            service("api", 50, true),
            service("database", 600, true),
            service("cache", 20, false),
        ];
        let start = Instant::now();
        let report = check_all(services, Duration::from_millis(150)).await;
        let took = start.elapsed();
        assert_eq!(
            report,
            vec![
                ("api".to_string(), Status::Up),
                ("database".to_string(), Status::Timeout),
                ("cache".to_string(), Status::Down),
            ]
        );
        assert!(took < Duration::from_millis(450), "took {took:?}: did the checks run one by one, or wait for the slow one?");
    }

    #[tokio::test]
    async fn checks_many_services_at_once() {
        let services: Vec<Service> = (0..20).map(|i| service(&format!("svc{i}"), 100, true)).collect();
        let start = Instant::now();
        let report = check_all(services, Duration::from_millis(500)).await;
        assert_eq!(report.len(), 20);
        assert!(report.iter().all(|(_, status)| *status == Status::Up));
        assert!(start.elapsed() < Duration::from_millis(450));
    }

    #[tokio::test]
    async fn an_empty_page_is_fine() {
        assert!(check_all(Vec::new(), Duration::from_millis(10)).await.is_empty());
    }
}
