use std::pin::Pin;
use std::task::Context;

enum Either<T> {
    Left,
    Right(T),
}

struct Stream;

impl Stream {
    fn boxed(self: Box<Self>) {
        let () = ();
    }

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) {
        let _ = cx;
        let _ = self;
    }
}

fn nested_units(value: Either<(Result<(), ()>, ())>) {
    match value {
        Either::Right((Ok(()), _)) => (),
        _ => (),
    }
}

fn unit_parameter((): ()) {
    let () = ();
    match () {
        () => (),
    }
}

fn inclusive_slice(buf: &[u8], last_split: usize, delimiter: usize) -> &[u8] {
    let _ = last_split..delimiter;
    for index in last_split..=delimiter {
        let _ = index;
    }
    &buf[last_split..=delimiter]
}
