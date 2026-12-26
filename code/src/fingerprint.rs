//! SHA-256, the fingerprint of a text.

/// The first bits of the fractional parts of the cube roots of the first 64
/// prime numbers. The standard asks for these.
fn constants() -> ([u32; 8], [u32; 64]) {
    let is_prime = |n: &u128| !(2..*n).any(|d| n.is_multiple_of(d));
    let mut primes = (2u128..).filter(is_prime);
    let mut squares = [0; 8];
    let mut cubes = [0; 64];
    for i in 0..64 {
        let prime = primes.next().expect("there are always more primes");
        if i < 8 {
            squares[i] = root(prime << 64, 2) as u32;
        }
        cubes[i] = root(prime << 96, 3) as u32;
    }
    (squares, cubes)
}

/// The largest whole number whose `power` is not more than `n`.
fn root(n: u128, power: u32) -> u128 {
    let (mut low, mut high) = (0, 1u128 << 40);
    while high - low > 1 {
        let middle = (low + high) / 2;
        if middle.checked_pow(power).is_some_and(|p| p <= n) {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// The fingerprint of a text, as 64 letters and digits.
pub fn fingerprint(text: &str) -> String {
    let (mut state, k) = constants();
    let mut bytes = text.as_bytes().to_vec();
    let bits = 8 * bytes.len() as u64;
    bytes.push(0x80);
    while bytes.len() % 64 != 56 {
        bytes.push(0);
    }
    bytes.extend(bits.to_be_bytes());

    for block in bytes.chunks(64) {
        let mut w = [0u32; 64];
        for (i, four) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([four[0], four[1], four[2], four[3]]);
        }
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 =
                e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice = (e & f) ^ (!e & g);
            let one = h
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(k[i])
                .wrapping_add(w[i]);
            let s0 =
                a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let two = s0.wrapping_add(majority);
            (h, g, f, e) = (g, f, e, d.wrapping_add(one));
            (d, c, b, a) = (c, b, a, one.wrapping_add(two));
        }
        for (old, new) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *old = old.wrapping_add(new);
        }
    }
    state.iter().map(|word| format!("{word:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_examples_of_the_standard() {
        assert_eq!(
            fingerprint("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            fingerprint(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let two = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(
            fingerprint(two),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }
}
