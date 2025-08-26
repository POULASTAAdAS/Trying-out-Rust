fn main() {
    let a: i32 = -20; // the number of bits -> i32 means 32 bits i16 means 16 bits
    let b: u32 = 10; // the number of bits -> u32 means 32 bits u16 means 16 bits same as above but unsigned
    let c = a + b.cast_signed();

    println!("{}", c.to_string());
}
