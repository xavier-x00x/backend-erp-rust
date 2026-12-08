//! Generator hash bcrypt untuk seed/rotasi password.
//!
//! Contoh: `cargo run -q -p shared --example hash_password -- 'Admin#12345'`

fn main() {
    let plain = std::env::args().nth(1).expect("butuh argumen password");
    println!(
        "{}",
        shared::password::hash_password(&plain).expect("hash sukses")
    );
}
