//! A receive that failed is not a message (RFC-0.57-008 F1).
//!
//! Eight services used to turn a failed `sys_ipc_recv_msg` into a message: label `0`, words `0`, sender `0` (`init`'s image id), and went on as
//! if it had been asked something. Others answered nobody, or looped on the failure without a word, so a service that could not receive at all
//! looked, from the console, like a service with nothing to do.
//!
//! [`Listener::recv`] is the one receive a service loop makes:
//!
//! * `Some(`[`Message`]`)` is a message. It has a label, four words (a word that was not sent is zero) and the kernel-attested sender.
//! * `None` is a receive that failed. **It has no label, no words and no sender.** The listener has already said so on the console, **once**
//!   (with the error), and has yielded; the loop answers nobody and asks again.
//!
//! A client that waits for one answer uses [`answer`], which says that there was none and does not ask again.
//!
//! The service images have no writable statics, so "once" is a field of a value the loop owns, not a flag in the image: [`Listener::new`] before
//! the loop, `recv` in it. A run of failures says one line; a receive that succeeds ends the run, and the next failure is news again.

use core::fmt::Write;

use fjell_syscall::{sys_debug_write, sys_ipc_recv_msg, sys_yield};

/// One received message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Message {
    /// The label of the message (the tag's low sixteen bits, as the kernel delivered it).
    pub label: u16,
    /// The four words. A word the sender did not send is zero.
    pub words: [usize; 4],
    /// The kernel-attested identity of the sender, as `sys_ipc_recv_msg` returns it (decode it with `fjell_syscall::ipc_sender_image_id`).
    pub sender: usize,
}

/// A serving loop's receive, and what it says when the receive fails.
pub struct Listener {
    who: &'static str,
    said: bool,
}

impl Listener {
    /// A listener for the service called `who` (the name its console lines carry). Make it before the loop.
    pub const fn new(who: &'static str) -> Self {
        Self { who, said: false }
    }

    /// Block until a message arrives on `ep` (a slot of this task's capability space).
    ///
    /// `None`: the receive failed. The first failure of a run is on the console as `<who>: receive failed: <error>; ...`; every failure yields.
    pub fn recv(&mut self, ep: u32) -> Option<Message> {
        match sys_ipc_recv_msg(ep) {
            Ok((label, w0, w1, w2, w3, sender)) => {
                self.received();
                Some(Message {
                    label,
                    words: [w0, w1, w2, w3],
                    sender,
                })
            }
            Err(error) => {
                if self.should_say() {
                    let _ = writeln!(
                        Console,
                        "{}: receive failed: {:?}; nothing is answered, it yields and tries again",
                        self.who, error
                    );
                }
                sys_yield();
                None
            }
        }
    }

    /// Whether this failure is the first of its run (and so is said). The decision is here, apart from the console, so a host test runs it.
    fn should_say(&mut self) -> bool {
        let first = !self.said;
        self.said = true;
        first
    }

    /// A receive succeeded: the next failure is news again. Apart from the syscall for the same reason, and the one [`Listener::recv`] runs.
    fn received(&mut self) {
        self.said = false;
    }
}

/// Wait on `ep` for **one** answer: what a client does after it has asked, where a serving loop uses a [`Listener`].
///
/// `None` is *no answer*: the receive failed. It is on the console, with the error, as what it is -- this does not try again, and does not say
/// that it will. The caller decides what having no answer means; it is not a wrong answer, and it has no label.
pub fn answer(who: &str, ep: u32) -> Option<Message> {
    match sys_ipc_recv_msg(ep) {
        Ok((label, w0, w1, w2, w3, sender)) => Some(Message {
            label,
            words: [w0, w1, w2, w3],
            sender,
        }),
        Err(error) => {
            let _ = writeln!(
                Console,
                "{who}: no answer: the receive failed: {error:?}; it is not tried again"
            );
            None
        }
    }
}

/// The debug console as a `fmt::Write`, so the error is printed by name (`InvalidCap`) without a buffer.
struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        sys_debug_write(s);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_of_failures_says_one_line() {
        let mut l = Listener::new("svc");
        assert!(l.should_say(), "the first failure is said");
        for _ in 0..100 {
            assert!(!l.should_say(), "the rest of the run is not");
        }
    }

    #[test]
    fn a_receive_that_succeeds_ends_the_run() {
        let mut l = Listener::new("svc");
        assert!(l.should_say());
        l.received();
        assert!(l.should_say(), "the next failure is news again");
        assert!(!l.should_say());
    }
}
