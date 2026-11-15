trait Service<T> {
    type Future;
}

struct IncomingStream<'a, L>(&'a L);
struct EventDataWriter;

fn qualified<'a, M, L>()
where
    M: Send,
    for<'a> <M as Service<IncomingStream<'a, L>>>::Future: Send,
{
    let writer: &'a mut EventDataWriter = todo!();
    let _ = writer;
}

fn attributed_const() {
    #[allow(dead_code)]
    const COUNT: usize = 1;
    let _ = COUNT;
}

fn attributed_tail() -> usize {
    #[cfg(test)]
    panic!("test only")
}
