//! The station of the tenth floor: a very small runtime for `async`, in about a hundred lines.
//!
//! Rust knows `async` and `.await`, but it brings along nobody who runs them. In a real program you take a library for
//! that, mostly Tokio. This one here is for learning: one thread, and a clock of its own that jumps to wherever the next
//! thing happens. So `wait(10)` is over at once, and it's still 10 minutes later.
//!
//! The game puts this file next to your code whenever it says `station::` somewhere.

use std::cell::{Cell, RefCell};
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::task::{Context, Poll, Wake, Waker};

thread_local! {
    /// Which minute it is.
    static NOW: Cell<u32> = const { Cell::new(0) };
    static ASKED: Cell<u32> = const { Cell::new(0) };
    /// Who wants to be woken, and when.
    static ALARMS: RefCell<Vec<(u32, Waker)>> = const { RefCell::new(Vec::new()) };
}

/// The bell on the desk of the station master. Whoever rings it wants to be asked again.
struct Bell(AtomicBool);

impl Wake for Bell {
    fn wake(self: Arc<Self>) {
        self.0.store(true, SeqCst);
    }
}

/// Which minute it is, counted from when the station master began.
pub fn clock() -> u32 {
    NOW.get()
}

/// How often the station master had to ask.
pub fn asked() -> u32 {
    ASKED.get()
}

/// The station master: asks this future until it's done, and gives you what came out. In Tokio it's `block_on`, and
/// `#[tokio::main]` writes that for you.
pub fn run<F: Future>(job: F) -> F::Output {
    NOW.set(0);
    ASKED.set(0);
    ALARMS.take();
    let bell = Arc::new(Bell(AtomicBool::new(true)));
    let waker = Waker::from(bell.clone());
    let mut cx = Context::from_waker(&waker);
    let mut job = pin!(job);
    loop {
        // Nobody is asked before the bell rings.
        let mut in_this_minute = 0;
        while bell.0.swap(false, SeqCst) {
            in_this_minute += 1;
            if in_this_minute > 5000 {
                panic!("the bell rings all the time, so the clock never moves on");
            }
            ASKED.set(ASKED.get() + 1);
            if let Poll::Ready(done) = job.as_mut().poll(&mut cx) {
                return done;
            }
        }
        // Everybody waits. So the clock jumps to the next alarm, and that one rings the bell.
        let mut alarms = ALARMS.take();
        let Some(next) = alarms.iter().map(|(at, _)| *at).min() else {
            panic!("everybody's waiting, and nobody will ever ring the bell");
        };
        NOW.set(next);
        for (_, waker) in alarms.extract_if(.., |(at, _)| *at <= next) {
            waker.wake();
        }
        ALARMS.with_borrow_mut(|all| all.append(&mut alarms));
    }
}

/// Done after this many minutes, and whoever else has something to do can do it meanwhile. In Tokio: `sleep`.
pub async fn wait(minutes: u32) {
    let until = clock() + minutes;
    poll_fn(|cx| {
        if clock() >= until {
            return Poll::Ready(());
        }
        ALARMS.with_borrow_mut(|all| all.push((until, cx.waker().clone())));
        Poll::Pending
    })
    .await
}

/// Both at the same time. It's done when both are. In Tokio: `join!`.
pub async fn both<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    let (mut from_a, mut from_b) = (None, None);
    poll_fn(|cx| {
        if from_a.is_none()
            && let Poll::Ready(done) = a.as_mut().poll(cx)
        {
            from_a = Some(done);
        }
        if from_b.is_none()
            && let Poll::Ready(done) = b.as_mut().poll(cx)
        {
            from_b = Some(done);
        }
        match (from_a.take(), from_b.take()) {
            (Some(a), Some(b)) => Poll::Ready((a, b)),
            rest => {
                (from_a, from_b) = rest;
                Poll::Pending
            }
        }
    })
    .await
}

/// All of them at the same time, and what they brought, in the order of your list. Elsewhere it's called `join_all`.
pub async fn all<F: Future>(jobs: Vec<F>) -> Vec<F::Output> {
    let mut jobs: Vec<_> = jobs.into_iter().map(Box::pin).collect();
    let mut done: Vec<Option<F::Output>> = jobs.iter().map(|_| None).collect();
    poll_fn(|cx| {
        for (job, place) in jobs.iter_mut().zip(&mut done) {
            if place.is_none()
                && let Poll::Ready(result) = job.as_mut().poll(cx)
            {
                *place = Some(result);
            }
        }
        if done.iter().all(Option::is_some) { Poll::Ready(done.iter_mut().map_while(Option::take).collect()) } else { Poll::Pending }
    })
    .await
}

/// `Some` if it's done in time. Otherwise `None`, and the job is dropped where it stands. In Tokio: `timeout`.
pub async fn within<F: Future>(minutes: u32, job: F) -> Option<F::Output> {
    let (mut job, mut alarm) = (pin!(job), pin!(wait(minutes)));
    poll_fn(|cx| {
        if let Poll::Ready(done) = job.as_mut().poll(cx) {
            return Poll::Ready(Some(done));
        }
        alarm.as_mut().poll(cx).map(|()| None)
    })
    .await
}
