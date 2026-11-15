static COUNT: usize = 3;

fn count_kind(value: usize) -> ! {
    if value == 0 {
        panic!("zero")
    }
    unreachable!()
}

fn response(seconds: u64, millis: u64) {
    #[cfg(unix)]
    if seconds > 0 {
        return;
    } else if millis < 100 {
        return;
    }
}

fn configured() {
    static LOCAL: usize = 1;

    #[cfg(test)]
    if LOCAL > 0 {
        let _enabled = true;
    }
}
