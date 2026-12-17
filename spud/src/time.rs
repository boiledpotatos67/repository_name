use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll},
    thread,
    time::Duration,
};

#[must_use]
pub struct Time {
    duration: Duration,
    started: bool,
    completed: Arc<AtomicBool>,
}

impl Time {
    pub fn new(duration: Duration) -> Self {
        Time {
            duration,
            started: false,
            completed: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl Future for Time {
    type Output = ();
    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.completed.load(Ordering::SeqCst) {
            return Poll::Ready(());
        }
        if !self.started {
            self.started = true;

            let some_cloned = cx.waker().clone();
            let duration = self.duration;
            let cloned = self.completed.clone();

            thread::spawn(move || {
                thread::sleep(duration);
                cloned.store(true, Ordering::SeqCst);
                some_cloned.wake();
            });
        };

        Poll::Pending
    }
}
