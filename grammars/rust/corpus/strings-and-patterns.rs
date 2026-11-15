mod strings_and_patterns {
    struct Listener {
        listener: usize,
    }

    fn parse(listener: Listener, reference: &mut u8) {
        let multiline = "first line
second line";
        let continued = "first line\
            second line";
        let Listener { mut listener } = listener;
        let _ = |&byte| byte;
        let &mut value = reference;
        let _ = (multiline, continued, listener, value);
    }
}
