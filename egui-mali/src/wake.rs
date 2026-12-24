//! When to draw next. Set by any thread, waited for by the one that draws.

use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Times {
    /// None when nothing asks for a new image.
    due: Option<Instant>,
    not_before: Option<Instant>,
}

#[derive(Default)]
pub struct Wake {
    times: Mutex<Times>,
    changed: Condvar,
}

impl Wake {
    /// Draw after `delay`, or earlier if something else asked for it. egui
    /// says "never" with a very long delay.
    pub fn after(&self, delay: Duration) {
        let Some(asked) = Instant::now().checked_add(delay) else {
            return;
        };
        let mut times = self.times.lock().unwrap_or_else(PoisonError::into_inner);
        if times.due.is_none_or(|due| asked < due) {
            times.due = Some(asked);
            self.changed.notify_one();
        }
    }

    /// Hold back the next image, whatever is asked.
    pub fn not_before(&self, time: Instant) {
        let mut times = self.times.lock().unwrap_or_else(PoisonError::into_inner);
        times.not_before = Some(time);
    }

    /// Wait until it is time to draw, and forget what was asked until then.
    pub fn wait(&self) {
        let mut times = self.times.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let now = Instant::now();
            let due = times
                .due
                .map(|due| times.not_before.map_or(due, |time| due.max(time)));
            times = match due {
                Some(due) if due <= now => {
                    *times = Times::default();
                    return;
                }
                Some(due) => {
                    self.changed
                        .wait_timeout(times, due - now)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0
                }
                None => self
                    .changed
                    .wait(times)
                    .unwrap_or_else(PoisonError::into_inner),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::thread;

    use super::*;

    const SHORT: Duration = Duration::from_millis(20);
    const LONG: Duration = Duration::from_secs(60);

    #[test]
    fn the_earliest_request_wins() {
        let wake = Wake::default();
        let start = Instant::now();
        wake.after(LONG);
        wake.after(SHORT);
        wake.after(LONG);
        wake.wait();
        assert!(start.elapsed() >= SHORT && start.elapsed() < LONG);
    }

    #[test]
    fn another_thread_interrupts_a_wait() {
        let wake = Arc::new(Wake::default());
        wake.after(Duration::MAX); // never
        let other = wake.clone();
        let thread = thread::spawn(move || {
            thread::sleep(SHORT);
            other.after(Duration::ZERO);
        });
        wake.wait();
        thread.join().unwrap();
    }

    #[test]
    fn a_request_can_be_held_back() {
        let wake = Wake::default();
        let start = Instant::now();
        wake.not_before(start + SHORT);
        wake.after(Duration::ZERO);
        wake.wait();
        assert!(start.elapsed() >= SHORT);
    }
}
