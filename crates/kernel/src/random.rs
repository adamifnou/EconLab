//! Seeded random numbers.

use crate::error::RandomError;
use crate::schema::EntityId;

/// A stream of random numbers. Each number is calculated from the stream's key and its place
/// in the stream, so nothing is shared with any other stream.
#[derive(Debug, Clone)]
pub struct Random {
    key: [u64; 2],
    drawn: u64,
}

impl Random {
    /// The stream for a model's setup, before a `Simulation` exists.
    pub fn new(seed: u64, stream: &str) -> Random {
        Random::keyed(seed, "", stream, 0)
    }

    /// The stream a process draws in one tick; setup is process `""` at tick 0.
    pub(crate) fn keyed(seed: u64, process: &str, stream: &str, tick: u64) -> Random {
        let mut message = Vec::new();
        push_text(&mut message, process);
        push_text(&mut message, stream);
        message.extend_from_slice(&tick.to_le_bytes());
        Random {
            key: [0, 1].map(|n| sip(seed, n, &message)),
            drawn: 0,
        }
    }

    /// A number from 0 up to but not including 1, with 53 random bits.
    pub fn fraction(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A whole number from `min` to `max`, both included, each equally likely.
    /// Draws nothing if `min` is above `max`.
    pub fn between(&mut self, min: i64, max: i64) -> Result<i64, RandomError> {
        if min > max {
            return Err(RandomError::EmptyRange { min, max });
        }
        // Up to 2^64, so wider than u64.
        let n = (max as i128 - min as i128 + 1) as u128;
        // Scaling x * n / 2^64, not taking x % n, keeps results close when n changes slightly,
        // so runs with slightly different limits stay comparable. Each result owns 2^64 / n draws,
        // give or take one: redrawing the `2^64 mod n` surplus draws makes every result equally likely.
        let surplus = (1u128 << 64) % n;
        let offset = loop {
            let product = self.next_u64() as u128 * n;
            if product & u128::from(u64::MAX) >= surplus {
                break (product >> 64) as u64;
            }
        };
        // Two's complement: adding the offset modulo 2^64 lands in min..=max without overflow.
        Ok(min.wrapping_add(offset as i64))
    }

    /// Puts the items in random order, each order equally likely.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.between(0, i as i64).expect("0 is not above i");
            items.swap(i, j as usize);
        }
    }

    /// The stream for one entity. It ignores how many numbers this stream has drawn, so an
    /// entity's luck does not shift with unrelated draws. Order matters for pairs:
    /// `for_entity(a).for_entity(b)` differs from `for_entity(b).for_entity(a)`.
    /// Asking twice for the same entity's stream starts the same numbers again.
    pub fn for_entity(&self, id: EntityId) -> Random {
        self.split(id.0)
    }

    /// The stream for a number, as `for_entity` gives for the entity with that number.
    pub fn split(&self, n: u64) -> Random {
        let key = [0u64, 1].map(|half| {
            let mut message = [0u8; 16];
            message[..8].copy_from_slice(&n.to_le_bytes());
            message[8..].copy_from_slice(&half.to_le_bytes());
            sip(self.key[0], self.key[1], &message)
        });
        Random { key, drawn: 0 }
    }

    pub fn next_u64(&mut self) -> u64 {
        let x = sip(self.key[0], self.key[1], &self.drawn.to_le_bytes());
        self.drawn = self.drawn.wrapping_add(1);
        x
    }
}

/// Text is its byte length followed by its UTF-8 bytes.
fn push_text(message: &mut Vec<u8>, text: &str) {
    message.extend_from_slice(&(text.len() as u64).to_le_bytes());
    message.extend_from_slice(text.as_bytes());
}

/// SipHash-2-4 of the text's UTF-8 bytes under the fixed key (0, 0): a stable fingerprint, not a secret.
pub fn hash_text(text: &str) -> u64 {
    sip(0, 0, text.as_bytes())
}

/// SipHash-2-4 with 64-bit output. Written out, not taken from `std`, whose hasher may change.
fn sip(k0: u64, k1: u64, message: &[u8]) -> u64 {
    let mut v = [
        k0 ^ 0x736f6d6570736575,
        k1 ^ 0x646f72616e646f6d,
        k0 ^ 0x6c7967656e657261,
        k1 ^ 0x7465646279746573,
    ];
    let (chunks, rest) = message.as_chunks::<8>();
    for chunk in chunks {
        let m = u64::from_le_bytes(*chunk);
        v[3] ^= m;
        round(&mut v);
        round(&mut v);
        v[0] ^= m;
    }
    let mut last = [0u8; 8];
    last[..rest.len()].copy_from_slice(rest);
    last[7] = message.len() as u8; // the length modulo 256
    let m = u64::from_le_bytes(last);
    v[3] ^= m;
    round(&mut v);
    round(&mut v);
    v[0] ^= m;
    v[2] ^= 0xff;
    for _ in 0..4 {
        round(&mut v);
    }
    v[0] ^ v[1] ^ v[2] ^ v[3]
}

fn round(v: &mut [u64; 4]) {
    v[0] = v[0].wrapping_add(v[1]);
    v[1] = v[1].rotate_left(13) ^ v[0];
    v[0] = v[0].rotate_left(32);
    v[2] = v[2].wrapping_add(v[3]);
    v[3] = v[3].rotate_left(16) ^ v[2];
    v[0] = v[0].wrapping_add(v[3]);
    v[3] = v[3].rotate_left(21) ^ v[0];
    v[2] = v[2].wrapping_add(v[1]);
    v[1] = v[1].rotate_left(17) ^ v[2];
    v[2] = v[2].rotate_left(32);
}

#[cfg(test)]
mod tests;
