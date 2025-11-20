fn f<T: WithAssoc<Assoc = U>, U>(value: T) {
    let ptr: *const Wrapper<T> = (&raw const value).cast();
    unsafe { &*ptr };
}

struct Wrapper<T: WithAssoc> {
    assoc2: <T::Assoc as WithAssoc>::Assoc,
    value: T, // comment out for an ICE on both stable and nightly
}

trait WithAssoc {
    type Assoc: WithAssoc;
}
