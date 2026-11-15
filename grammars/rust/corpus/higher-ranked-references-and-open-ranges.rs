fn compare<T>()
where
    T: Send,
    for<'a> &'a str: PartialEq<T>,
{
}

fn suffix(buf: &[u8], last_split: usize) -> &[u8] {
    &buf[last_split..]
}

fn open_ranges(start: usize, ready: bool) {
    let suffix = start..;
    let _ = suffix;
    if ready {
        for index in start.. {
            let _ = index;
            break;
        }
    }
    for index in start + 1.. {
        let _ = index;
        break;
    }
    let _ = start..=start + 1;
}
