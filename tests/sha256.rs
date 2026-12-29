//! SHA-256 against FIPS 180-4 / NIST vectors, and streaming == one-shot.
mod common;
use honest_core::sha256::hex;
use honest_core::Sha256;

fn h(data: &[u8]) -> String {
    let d = Sha256::digest_parts(&[data]);
    String::from_utf8(hex(&d).to_vec()).unwrap()
}

#[test]
fn fips_vectors() {
    assert_eq!(
        h(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        h(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        h(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        h(b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu"),
        "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1"
    );
}

#[test]
fn million_a() {
    let mut s = Sha256::new();
    let block = [b'a'; 1000];
    for _ in 0..1000 {
        s.update(&block);
    }
    let d = s.finalize();
    assert_eq!(
        String::from_utf8(hex(&d).to_vec()).unwrap(),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn prop_streaming_equals_one_shot() {
    common::check(1, 400, |r| {
        let n = r.below(300) as usize;
        let data: Vec<u8> = (0..n).map(|_| r.next_u64() as u8).collect();
        let one = Sha256::digest_parts(&[&data]);
        let mut s = Sha256::new();
        let mut i = 0;
        while i < n {
            let take = 1 + r.below(80) as usize;
            let j = (i + take).min(n);
            s.update(&data[i..j]);
            i = j;
        }
        assert_eq!(s.finalize(), one, "len {n}");
    });
}
