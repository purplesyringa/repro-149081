fn f<T: WithAssoc<Assoc = U>, U>(ptr: *const Wrapper<T>) {
    unsafe { &*ptr };
}

struct Wrapper<T: WithAssoc> {
    assoc2: <T::Assoc as WithAssoc>::Assoc,
    value: T, // comment out for an ICE on both stable and nightly
}

trait WithAssoc {
    type Assoc: WithAssoc;
}
