//! Priority of the threads that must not be late: sound and MIDI.

/// Run the calling thread before every normal one. Threads that it creates
/// stay normal.
///
/// This needs root, as on the console. Elsewhere nothing changes: the laptop
/// is fast enough.
pub fn prioritize() {
    let parameters = libc::sched_param { sched_priority: 10 };
    // SAFETY: 0 is the calling thread, and `parameters` lives through the call.
    unsafe {
        libc::sched_setscheduler(0, libc::SCHED_FIFO | libc::SCHED_RESET_ON_FORK, &parameters);
    }
}
