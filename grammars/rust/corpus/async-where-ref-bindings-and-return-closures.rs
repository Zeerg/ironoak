async fn handle_connection<T>(value: T)
where
    T: Send,
{
    let _ = value;
}

enum Message {
    Text(String),
    Binary(Vec<u8>),
    Close(Option<String>),
}

fn ref_patterns(message: Message) {
    let _ = match message {
        Message::Text(ref string) => string.len(),
        Message::Binary(ref data) => data.len(),
        Message::Close(Some(ref frame)) => frame.len(),
        Message::Close(None) => 0,
    };
    let ref borrowed = message;
    let _ = borrowed;
}

fn mut_pattern(mut message: Message) {
    let _ = match message {
        Message::Text(ref mut string) => string.len(),
        _ => 0,
    };
}

fn direct_binding(value: usize) {
    let _ = match value {
        ref direct => *direct,
    };
    let ref mut local = 1;
    let _ = local;
    let _ = stringify!(ref value, ref mut local);
}

fn explicit_return_closures() {
    let transform = |mut res: usize| -> usize { res += 1; res };
    let _ = transform(0);
    let unit = || -> () {};
    let _ = unit();
    let offset = 1;
    let moved = move |value| -> usize { value + offset };
    let _ = moved(2);
    let captured = move || -> usize { offset };
    let _ = captured();
    if let predicate = || -> bool { true } {
        let _ = predicate();
    }
}
