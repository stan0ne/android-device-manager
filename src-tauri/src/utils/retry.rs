use std::future::Future;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct RetryPolicy {
    pub attempts: u8,
    pub delay: Duration,
}

impl RetryPolicy {
    pub fn new(attempts: u8, delay: Duration) -> Self {
        Self { attempts, delay }
    }

    pub async fn run<T, E, TOperation, TFuture>(&self, operation: TOperation) -> Result<T, E>
    where
        TOperation: Fn() -> TFuture,
        TFuture: Future<Output = Result<T, E>>,
    {
        let mut attempt: u8 = 1;

        loop {
            let result: Result<T, E> = operation().await;

            if result.is_ok() || attempt >= self.attempts {
                return result;
            }

            attempt += 1;
            tokio::time::sleep(self.delay).await;
        }
    }
}
