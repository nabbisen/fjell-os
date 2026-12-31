//! Who may publish into the stream (RFC-0.57-012 D1, E-202).
//!
//! The stream used to take a publish from whoever could ask it anything: every presentation held the capability that
//! publishing needs, so a presentation that had been taken over could write the state that another presentation shows.
//! The stream now asks **who** is publishing, the way it already asks who is a presentation: by the image id that the
//! **kernel** puts on a message, never by a word the message carries. [`Publishers`] is the table and the decision, with
//! no syscall and no console, so that the host runs it.
//!
//! * A sender in the table is a publisher, and has a number. The stream keeps one buffer for each number, so that one
//!   publisher that has begun a message cannot break off the message of another (a single buffer did).
//! * Any other sender is refused. The decision says whether this is the **first** refusal of that program; the stream
//!   prints one line for it and no more, so that a program that is refused for ever cannot fill the console through the
//!   stream. The memory for that is fixed: one bit for each image id below 128 (every id the kernel gives out is), and one
//!   more for all ids above, which has no business to exist and is said once as one.

/// What the table says about one sender.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission {
    /// The sender is in the table, at this place. It has a buffer of its own at the same place.
    Publisher(usize),
    /// The sender is not. `first` is true the first time this program is refused, and only then is it said.
    Refused { first: bool },
}

/// The table of the programs that may publish, and which refused programs have been said.
pub struct Publishers<const P: usize> {
    ids: [u16; P],
    said: u128,
    said_beyond: bool,
}

impl<const P: usize> Publishers<P> {
    /// `ids` are the image ids of the publishers, in the order that the stream keeps their buffers.
    pub const fn new(ids: [u16; P]) -> Self {
        Publishers {
            ids,
            said: 0,
            said_beyond: false,
        }
    }

    /// Decide for the image id that the kernel names as the sender of a message.
    pub fn admit(&mut self, sender_image_id: u16) -> Admission {
        if let Some(i) = self.ids.iter().position(|id| *id == sender_image_id) {
            return Admission::Publisher(i);
        }
        let first = if sender_image_id < 128 {
            let bit = 1u128 << sender_image_id;
            let first = self.said & bit == 0;
            self.said |= bit;
            first
        } else {
            let first = !self.said_beyond;
            self.said_beyond = true;
            first
        };
        Admission::Refused { first }
    }
}
