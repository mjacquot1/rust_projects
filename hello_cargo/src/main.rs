fn main() {
    let s = "hello";
    println!("{}", s);
    {                      // s is not valid here, since it's not yet declared
    let s = "sup";   // s is valid from this point forward

    println!("{}", s);
    // do stuff with s
}                      // this scope is now over, and s is no longer valid

println!("{}", s);
}
